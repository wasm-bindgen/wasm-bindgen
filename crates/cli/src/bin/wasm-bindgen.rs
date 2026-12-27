use std::{env, mem, process};

// All threads allocate at the same time, which libc's allocator is slow at.
#[cfg(target_os = "linux")]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    env_logger::init();
    let err = match wasm_bindgen_cli::wasm_bindgen::run_cli(env::args_os()) {
        Ok(output) => {
            // The process is about to exit, so don't spend time on freeing
            // every function of the module.
            mem::forget(output);
            return;
        }
        Err(e) => e,
    };
    eprintln!("error: {err:?}");
    process::exit(1);
}
