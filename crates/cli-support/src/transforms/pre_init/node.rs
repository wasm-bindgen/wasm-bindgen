//! A [`PreInitRunner`] that runs the module in Node, so in V8: the engine the
//! output runs on, with the same exception handling and JS tag semantics.
//! It needs no dependency in wasm-bindgen, only a Node on the build machine.

use std::env;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use anyhow::{bail, Context, Error};
use walrus::ValType;

use super::{
    GlobalValue, PreInitRun, PreInitRunner, PreInitState, GLOBAL_PREFIX, MEMORY_EXPORT, RUN_EXPORT,
};

const SCRIPT: &str = include_str!("node.mjs");

/// The oldest Node whose V8 runs wasm-bindgen's output (with
/// `--experimental-wasm-exnref` on 22).
pub const MIN_NODE_MAJOR: u32 = 22;

/// Runs the module with the `node` on `PATH`, or `NODE_BIN`.
pub struct NodeRunner {
    node: PathBuf,
}

impl NodeRunner {
    pub fn find() -> Result<NodeRunner, Error> {
        let node = env::var_os("NODE_BIN")
            .map(PathBuf::from)
            .unwrap_or_else(|| "node".into());
        Ok(NodeRunner { node })
    }

    fn major(&self) -> Result<u32, Error> {
        let output = Command::new(&self.node)
            .arg("--version")
            .output()
            .with_context(|| {
                format!(
                    "pre-init runs the module in Node at build time, and `{}` couldn't be run \
                     (set NODE_BIN to a Node {MIN_NODE_MAJOR} or later)",
                    self.node.display()
                )
            })?;
        let version = String::from_utf8_lossy(&output.stdout);
        version
            .trim()
            .strip_prefix('v')
            .and_then(|v| v.split('.').next())
            .and_then(|v| v.parse().ok())
            .with_context(|| format!("unexpected `node --version` output {:?}", version.trim()))
    }
}

impl PreInitRunner for NodeRunner {
    fn run(&self, run: &PreInitRun) -> Result<PreInitState, Error> {
        let major = self.major()?;
        if major < MIN_NODE_MAJOR {
            bail!(
                "pre-init needs Node {MIN_NODE_MAJOR} or later, and `{}` is Node {major}",
                self.node.display()
            );
        }
        let types = run
            .globals
            .iter()
            .map(|ty| match ty {
                ValType::I32 => "i32",
                ValType::I64 => "i64",
                ValType::F32 => "f32",
                _ => "f64",
            })
            .collect::<Vec<_>>();
        let config = serde_json::json!({
            "run": RUN_EXPORT,
            "memory": MEMORY_EXPORT,
            "globalPrefix": GLOBAL_PREFIX,
            "globals": types,
        });

        // The script, the module and the state all go through the process's
        // arguments and pipes, so concurrent snapshots share nothing.
        let mut cmd = Command::new(&self.node);
        // Node 22's V8 compiles wasm-bindgen's exception handling only with
        // this flag; later versions have it on.
        if major == 22 {
            cmd.arg("--experimental-wasm-exnref");
        }
        let mut child = cmd
            .arg("--input-type=module")
            .arg("-e")
            .arg(SCRIPT)
            .arg("--")
            .arg(config.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("failed to run node")?;
        let mut stdin = child.stdin.take().expect("stdin is piped");
        let output = std::thread::scope(|scope| {
            // Written from another thread so a script that fails before
            // reading all of it can't block us.
            let writer = scope.spawn(move || stdin.write_all(run.wasm));
            let output = child.wait_with_output();
            let _ = writer.join();
            output
        })
        .context("failed to run node")?;
        if !output.status.success() {
            bail!("{}", String::from_utf8_lossy(&output.stderr).trim());
        }
        parse_state(&output.stdout)
    }
}

/// Parses what the script writes: a line of JSON, then the memory.
fn parse_state(stdout: &[u8]) -> Result<PreInitState, Error> {
    let newline = stdout
        .iter()
        .position(|&b| b == b'\n')
        .context("pre-init: node wrote no state")?;
    let header: serde_json::Value = serde_json::from_slice(&stdout[..newline])
        .context("pre-init: node wrote a malformed state")?;
    let memory = &stdout[newline + 1..];
    let len = header
        .get("memory")
        .and_then(|n| n.as_u64())
        .context("pre-init: node wrote a malformed state")?;
    if len != memory.len() as u64 {
        bail!(
            "pre-init: node wrote {} bytes of memory, but said {len}",
            memory.len()
        );
    }
    let values = header
        .get("globals")
        .and_then(|g| g.as_array())
        .context("pre-init: node wrote a malformed state")?;
    let globals = values
        .iter()
        .map(|v| {
            let parse = |key: &str| v.get(key);
            Ok(if let Some(n) = parse("i32") {
                GlobalValue::I32(n.as_i64().context("i32")? as i32)
            } else if let Some(n) = parse("i64") {
                GlobalValue::I64(n.as_str().context("i64")?.parse()?)
            } else if let Some(n) = parse("f32") {
                GlobalValue::F32(n.as_u64().context("f32")? as u32)
            } else {
                GlobalValue::F64(
                    parse("f64")
                        .and_then(|n| n.as_str())
                        .context("f64")?
                        .parse()?,
                )
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    Ok(PreInitState {
        memory: memory.to_vec(),
        globals,
    })
}
