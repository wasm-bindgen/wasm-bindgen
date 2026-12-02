use crate::descriptor::{Descriptor, Function, SeqValue, SequenceCell, VectorKind};
use crate::wasm_conventions::get_function_table_entry;
use crate::wit::{AdapterType, ClosureDtor, Instruction, InstructionBuilder, OptionKind};
use crate::wit::{CellCount, CellLayout, InstructionData, StackChange};
use anyhow::{bail, Error};
use std::borrow::Cow;
use walrus::{ExportId, ValType};
use wasm_bindgen_shared::identifier::to_valid_ident;

fn closure_word_descriptor(memory64: bool) -> Descriptor {
    if memory64 {
        Descriptor::I64AsF64
    } else {
        Descriptor::I32
    }
}

impl InstructionBuilder<'_, '_> {
    /// Processes one more `Descriptor` as an argument to a JS function that
    /// Wasm is calling.
    ///
    /// This will internally skip `Unit` and otherwise build up the `bindings`
    /// map and ensure that it's correctly mapped from Wasm to JS.
    pub fn outgoing(&mut self, arg: &Descriptor) -> Result<(), Error> {
        if let Descriptor::Unit = arg {
            return Ok(());
        }
        // Similar rationale to `incoming.rs` around these sanity checks.
        let input_before = self.input.len();
        let output_before = self.output.len();
        self._outgoing(arg)?;

        assert!(input_before < self.input.len());
        if let Descriptor::Result(arg) = arg {
            if let Descriptor::Unit = &**arg {
                assert_eq!(output_before, self.output.len());
                return Ok(());
            }
        }
        assert_eq!(output_before + 1, self.output.len());
        Ok(())
    }

    fn _outgoing(&mut self, arg: &Descriptor) -> Result<(), Error> {
        match arg {
            Descriptor::Boolean => {
                self.instruction(
                    &[AdapterType::I32],
                    Instruction::BoolFromI32,
                    &[AdapterType::Bool],
                );
            }
            Descriptor::Externref => {
                self.instruction(
                    &[AdapterType::I32],
                    Instruction::ExternrefLoadOwned {
                        table_and_drop: None,
                    },
                    &[AdapterType::Externref],
                );
            }
            Descriptor::NamedExternref(name) => {
                self.instruction(
                    &[AdapterType::I32],
                    Instruction::ExternrefLoadOwned {
                        table_and_drop: None,
                    },
                    &[AdapterType::NamedExternref(name.clone())],
                );
            }
            Descriptor::I8 => self.outgoing_i32(AdapterType::S8),
            Descriptor::U8 => self.outgoing_i32(AdapterType::U8),
            Descriptor::I16 => self.outgoing_i32(AdapterType::S16),
            Descriptor::U16 => self.outgoing_i32(AdapterType::U16),
            Descriptor::I32 => self.outgoing_i32(AdapterType::S32),
            Descriptor::U32 => self.outgoing_i32(AdapterType::U32),
            Descriptor::I64 => self.outgoing_i64(AdapterType::I64),
            Descriptor::U64 => self.outgoing_i64(AdapterType::U64),
            Descriptor::I64AsF64 | Descriptor::U64AsF64 => {
                self.outgoing_f64();
            }
            Descriptor::RawPointer => {
                if self.cx.memory64() {
                    self.outgoing_f64();
                } else {
                    self.outgoing_i32(AdapterType::U32);
                }
            }
            Descriptor::I128 => {
                self.instruction(
                    &[AdapterType::I64, AdapterType::I64],
                    Instruction::WasmToInt128 { signed: true },
                    &[AdapterType::S128],
                );
            }
            Descriptor::U128 => {
                self.instruction(
                    &[AdapterType::I64, AdapterType::I64],
                    Instruction::WasmToInt128 { signed: false },
                    &[AdapterType::U128],
                );
            }
            Descriptor::F32 => {
                self.get(AdapterType::F32);
                self.output.push(AdapterType::F32);
            }
            Descriptor::F64 => {
                self.get(AdapterType::F64);
                self.output.push(AdapterType::F64);
            }
            Descriptor::Enum { name, .. } => {
                self.get(AdapterType::F64);
                self.output.push(AdapterType::Enum(name.clone()));
            }
            Descriptor::StringEnum { name, .. } => self.outgoing_string_enum(name),
            Descriptor::DynamicUnion { name, .. } => self.outgoing_dynamic_union(name)?,

            Descriptor::Char => {
                self.instruction(
                    &[AdapterType::I32],
                    Instruction::StringFromChar,
                    &[AdapterType::String],
                );
            }

            Descriptor::RustStruct { name: class, .. } => {
                let ptr_ty = if self.cx.memory64() {
                    AdapterType::F64
                } else {
                    self.ptr_ty()
                };
                self.instruction(
                    &[ptr_ty],
                    Instruction::RustFromI32 {
                        class: class.to_string(),
                    },
                    &[AdapterType::Struct(class.clone())],
                );
            }
            Descriptor::Ref(d) => self.outgoing_ref(false, d)?,
            Descriptor::RefMut(d) => self.outgoing_ref(true, d)?,

            Descriptor::CachedString => self.cached_string(true)?,

            Descriptor::String => {
                // fetch the ptr/length ...
                let ptr_ty = self.outgoing_internal_word_ty();
                self.get(ptr_ty.clone());
                self.get(ptr_ty);

                // ... then defer a call to `free` to happen later
                let free = self.cx.free()?;
                self.instructions.push(InstructionData {
                    instr: Instruction::DeferFree { free, align: 1 },
                    stack_change: StackChange::Modified {
                        popped: 2,
                        pushed: 2,
                    },
                });

                // ... and then convert it to a string type
                self.instructions.push(InstructionData {
                    instr: Instruction::MemoryToString(self.cx.memory()?),
                    stack_change: StackChange::Modified {
                        popped: 2,
                        pushed: 1,
                    },
                });
                self.output.push(AdapterType::String);
            }

            Descriptor::Vector(cell) => {
                let kind = match cell.sequence_cell() {
                    SequenceCell::InPlace(kind) => kind,
                    SequenceCell::Encoded(elem) => {
                        return self.outgoing_encoded_slice(elem, true, None)
                    }
                };
                let mem = self.cx.memory()?;
                let free = self.cx.free()?;
                let ptr_ty = self.outgoing_internal_word_ty();
                self.instruction(
                    &[ptr_ty.clone(), ptr_ty],
                    Instruction::VectorLoad {
                        kind: kind.clone(),
                        mem,
                        free,
                        mode: self.seq_value,
                    },
                    &[AdapterType::Vector(kind)],
                );
            }

            Descriptor::Option(inner) => self.outgoing_option(inner, OptionKind::Option)?,
            Descriptor::Nullable(inner) => match &**inner {
                Descriptor::Option(inner) => {
                    self.outgoing_option(inner, OptionKind::OptionNullable)?
                }
                inner => self.outgoing_option(inner, OptionKind::Nullable)?,
            },
            Descriptor::Result(d) => self.outgoing_result(d)?,

            Descriptor::Function(descriptor) => {
                // By-value &dyn Fn(...) (immutable)
                self.outgoing_function(false, descriptor, None)?;
            }

            Descriptor::Slice(_) | Descriptor::Cell(_) => {
                bail!("unsupported argument type for calling JS function from Rust: {arg:?}")
            }

            // A bare tuple spills to a single cell, which crosses
            // as its address.
            Descriptor::Tuple(_) => return self.outgoing_cells(arg, true, None, CellCount::One),

            // nothing to do
            Descriptor::Unit => {}

            // Largely synthetic and can't show up
            Descriptor::ClampedU8 => unreachable!(),

            Descriptor::NonNull => {
                if self.cx.memory64() {
                    self.get(AdapterType::F64);
                    self.output.push(AdapterType::NonNull);
                } else {
                    self.outgoing_i32(AdapterType::NonNull);
                }
            }

            Descriptor::Closure(d) => {
                self.outgoing_function(d.mutable, &d.function, Some(d.owned))?
            }

            Descriptor::SeqMode(mode, d) => {
                if let Err(reason) = d.seq_mode_fit(*mode) {
                    bail!("`{mode:?}` can't apply to this argument: {reason}");
                }
                self.seq_value = mode.value;
                let result = self.outgoing(d);
                self.seq_value = SeqValue::View;
                result?;
            }
        }
        Ok(())
    }

    fn outgoing_ref(&mut self, mutable: bool, arg: &Descriptor) -> Result<(), Error> {
        match arg {
            Descriptor::Externref => {
                self.instruction(
                    &[AdapterType::I32],
                    Instruction::TableGet,
                    &[AdapterType::Externref],
                );
            }
            Descriptor::NamedExternref(name) => {
                self.instruction(
                    &[AdapterType::I32],
                    Instruction::TableGet,
                    &[AdapterType::NamedExternref(name.clone())],
                );
            }
            Descriptor::CachedString => self.cached_string(false)?,

            Descriptor::String => {
                let ptr_ty = self.outgoing_internal_word_ty();
                self.instruction(
                    &[ptr_ty.clone(), ptr_ty],
                    Instruction::MemoryToString(self.cx.memory()?),
                    &[AdapterType::String],
                );
            }
            Descriptor::Slice(cell) | Descriptor::Vector(cell) => {
                let kind = match cell.sequence_cell() {
                    SequenceCell::InPlace(kind) => kind,
                    SequenceCell::Encoded(elem) => {
                        return self.outgoing_encoded_slice(elem, false, None)
                    }
                };
                let mem = self.cx.memory()?;
                let ptr_ty = self.outgoing_internal_word_ty();
                let mode = match arg {
                    Descriptor::Vector(_) => self.borrowed_vector_mode(mutable)?,
                    _ => self.lent_mode(mutable)?,
                };
                self.instruction(
                    &[ptr_ty.clone(), ptr_ty],
                    Instruction::View {
                        kind: kind.clone(),
                        mem,
                        mode,
                    },
                    &[AdapterType::Vector(kind)],
                );
            }

            Descriptor::Function(descriptor) => {
                self.outgoing_function(mutable, descriptor, None)?;
            }

            // A borrowed borrow or scalar crosses as the value itself, by copy.
            Descriptor::Ref(d) => self.outgoing_ref(mutable, &Self::behind_second_ref(d))?,
            Descriptor::I8
            | Descriptor::U8
            | Descriptor::I16
            | Descriptor::U16
            | Descriptor::I32
            | Descriptor::U32
            | Descriptor::I64
            | Descriptor::U64
            | Descriptor::I64AsF64
            | Descriptor::U64AsF64
            | Descriptor::I128
            | Descriptor::U128
            | Descriptor::F32
            | Descriptor::F64
            | Descriptor::Boolean
            | Descriptor::Char
            | Descriptor::Enum { .. }
            | Descriptor::StringEnum { .. } => self._outgoing(arg)?,

            Descriptor::Option(inner) => {
                self.outgoing_option_ref(mutable, inner, OptionKind::Option)?
            }
            Descriptor::Nullable(inner) => match &**inner {
                Descriptor::Option(inner) => {
                    self.outgoing_option_ref(mutable, inner, OptionKind::OptionNullable)?
                }
                inner => self.outgoing_option_ref(mutable, inner, OptionKind::Nullable)?,
            },

            // &mut dyn FnMut(...) emits RefMut(Function(...)) to signal that
            // a reentrancy guard is needed in the JS wrapper.
            Descriptor::RefMut(inner) => match inner.as_ref() {
                Descriptor::Function(descriptor) => {
                    self.outgoing_function(true, descriptor, None)?;
                }
                _ => bail!(
                    "unsupported reference argument type for calling JS function from Rust: {arg:?}"
                ),
            },

            _ => bail!(
                "unsupported reference argument type for calling JS function from Rust: {arg:?}"
            ),
        }
        Ok(())
    }

    // The function table never changes right now, so we can statically
    // look up the desired function.
    fn export_table_element(&mut self, idx: u32) -> ExportId {
        let module = &mut *self.cx.module;
        let func_id = get_function_table_entry(module, idx).unwrap();
        if let Some(export) = module
            .exports
            .iter()
            .find(|e| matches!(e.item, walrus::ExportItem::Function(id) if id == func_id))
        {
            return export.id();
        }
        let base = match &module.funcs.get(func_id).name {
            Some(name) => to_valid_ident(name),
            None => format!("__wasm_bindgen_func_elem_{}", func_id.index()),
        };
        // Distinct functions can share a demangled name: e.g. the closure
        // `invoke` shim for `dyn Fn(u32) -> u32` and for `dyn FnMut(u32) ->
        // u32` are different instantiations whose symbol names differ only
        // in a hash the demangler drops. Export names must be unique, so
        // suffix on collision.
        let mut name = base.clone();
        let mut n = 1;
        while module.exports.iter().any(|e| e.name == name) {
            n += 1;
            name = format!("{base}_{n}");
        }
        module.exports.add(&name, func_id)
    }

    fn outgoing_function(
        &mut self,
        mutable: bool,
        descriptor: &Function,
        owned_closure: Option<bool>,
    ) -> Result<(), Error> {
        let mut descriptor = descriptor.clone();
        // Synthesize the a/b arguments that aren't present in the
        // signature from wasm-bindgen but are present in the Wasm file.
        // On wasm64 these use the same number ABI as the rest of the
        // pointer-sized wasm-bindgen surface.
        let nargs = descriptor.arguments.len();
        let ptr_descriptor = closure_word_descriptor(self.cx.memory64());
        descriptor.arguments.insert(0, ptr_descriptor.clone());
        descriptor.arguments.insert(0, ptr_descriptor);
        let shim = self.export_table_element(descriptor.shim_idx);
        let dtor = match owned_closure {
            None => ClosureDtor::Immediate,
            Some(false) => ClosureDtor::Borrowed,
            Some(true) => ClosureDtor::OwnClosure,
        };
        if self.stored && self.returned && owned_closure.is_none() {
            bail!("a closure can't be lent by a value that Rust returns, which outlives the call");
        }
        let adapter = self.cx.export_adapter(shim, descriptor)?;
        // A stored word is the `f64` that `WasmWord` is in memory on memory64.
        let ptr_ty = if self.stored {
            self.outgoing_internal_word_ty()
        } else {
            self.ptr_ty()
        };
        self.instruction(
            &[ptr_ty.clone(), ptr_ty],
            Instruction::Closure {
                adapter,
                nargs,
                mutable,
                dtor,
            },
            &[AdapterType::Function],
        );
        Ok(())
    }

    fn outgoing_option(&mut self, arg: &Descriptor, option_kind: OptionKind) -> Result<(), Error> {
        match arg {
            Descriptor::Externref => {
                // This is set to `undefined` in the `None` case and otherwise
                // is the valid owned index.
                self.instruction(
                    &[AdapterType::I32],
                    Instruction::ExternrefLoadOwned {
                        table_and_drop: None,
                    },
                    &[AdapterType::Externref.option_kind(option_kind)],
                );
            }
            Descriptor::NamedExternref(name) => {
                self.instruction(
                    &[AdapterType::I32],
                    Instruction::ExternrefLoadOwned {
                        table_and_drop: None,
                    },
                    &[AdapterType::NamedExternref(name.clone()).option_kind(option_kind)],
                );
            }
            Descriptor::DynamicUnion { name, .. } => {
                // Dynamic unions share the externref ABI; reuse the externref
                // option lifting.
                self.instruction(
                    &[AdapterType::I32],
                    Instruction::ExternrefLoadOwned {
                        table_and_drop: None,
                    },
                    &[AdapterType::DynamicUnion(name.clone()).option_kind(option_kind)],
                );
            }
            Descriptor::I8 => self.out_option_sentinel32(AdapterType::S8, option_kind),
            Descriptor::U8 => self.out_option_sentinel32(AdapterType::U8, option_kind),
            Descriptor::I16 => self.out_option_sentinel32(AdapterType::S16, option_kind),
            Descriptor::U16 => self.out_option_sentinel32(AdapterType::U16, option_kind),
            Descriptor::I32 => self.out_option_sentinel64(AdapterType::S32, option_kind),
            Descriptor::U32 => self.out_option_sentinel64(AdapterType::U32, option_kind),
            Descriptor::I64AsF64 => self.out_option_sentinel64(AdapterType::I64, option_kind),
            Descriptor::U64AsF64 => self.out_option_sentinel64(AdapterType::U64, option_kind),
            Descriptor::I64 => self.option_native(true, ValType::I64, option_kind),
            Descriptor::U64 => self.option_native(false, ValType::I64, option_kind),
            Descriptor::F32 => self.out_option_sentinel64(AdapterType::F32, option_kind),
            Descriptor::F64 => self.option_native(true, ValType::F64, option_kind),
            Descriptor::I128 => {
                self.instruction(
                    &[AdapterType::I32, AdapterType::I64, AdapterType::I64],
                    Instruction::OptionWasmToInt128 {
                        signed: true,
                        kind: option_kind,
                    },
                    &[AdapterType::S128.option_kind(option_kind)],
                );
            }
            Descriptor::U128 => {
                self.instruction(
                    &[AdapterType::I32, AdapterType::I64, AdapterType::I64],
                    Instruction::OptionWasmToInt128 {
                        signed: false,
                        kind: option_kind,
                    },
                    &[AdapterType::U128.option_kind(option_kind)],
                );
            }
            Descriptor::Boolean => {
                self.instruction(
                    &[AdapterType::I32],
                    Instruction::OptionBoolFromI32 { kind: option_kind },
                    &[AdapterType::Bool.option_kind(option_kind)],
                );
            }
            Descriptor::Char => {
                self.instruction(
                    &[AdapterType::I32],
                    Instruction::OptionCharFromI32 { kind: option_kind },
                    &[AdapterType::String.option_kind(option_kind)],
                );
            }
            Descriptor::Enum { name, hole, .. } => {
                self.instruction(
                    &[AdapterType::F64],
                    Instruction::OptionEnumFromF64 {
                        hole: *hole,
                        kind: option_kind,
                    },
                    &[AdapterType::Enum(name.clone()).option_kind(option_kind)],
                );
            }
            Descriptor::StringEnum { name, hole, .. } => {
                self.instruction(
                    &[AdapterType::I32],
                    Instruction::OptionWasmToStringEnum {
                        name: name.clone(),
                        hole: *hole,
                        kind: option_kind,
                    },
                    &[AdapterType::StringEnum(name.clone()).option_kind(option_kind)],
                );
            }
            Descriptor::RustStruct { name, .. } => {
                let ptr_ty = if self.cx.memory64() {
                    AdapterType::F64
                } else {
                    self.ptr_ty()
                };
                self.instruction(
                    &[ptr_ty],
                    Instruction::OptionRustFromI32 {
                        class: name.to_string(),
                        kind: option_kind,
                    },
                    &[AdapterType::Struct(name.clone()).option_kind(option_kind)],
                );
            }
            Descriptor::Ref(d) => self.outgoing_option_ref(false, d, option_kind)?,
            Descriptor::RefMut(d) => self.outgoing_option_ref(true, d, option_kind)?,

            Descriptor::CachedString => self.cached_string(true)?,

            Descriptor::String | Descriptor::Vector(_) => {
                let kind = match arg {
                    Descriptor::Vector(cell) => match cell.sequence_cell() {
                        SequenceCell::InPlace(kind) => kind,
                        SequenceCell::Encoded(elem) => {
                            return self.outgoing_encoded_slice(elem, true, Some(option_kind))
                        }
                    },
                    _ => VectorKind::String,
                };
                let mem = self.cx.memory()?;
                let free = self.cx.free()?;
                let ptr_ty = self.outgoing_internal_word_ty();
                self.instruction(
                    &[ptr_ty.clone(), ptr_ty],
                    Instruction::OptionVectorLoad {
                        kind: kind.clone(),
                        mem,
                        free,
                        mode: self.seq_value,
                        option_kind,
                    },
                    &[AdapterType::Vector(kind).option_kind(option_kind)],
                );
            }

            Descriptor::NonNull if option_kind.nullable() => {
                self.out_option_sentinel64(AdapterType::U32, option_kind)
            }
            Descriptor::NonNull => {
                let ptr_ty = if self.cx.memory64() {
                    AdapterType::F64
                } else {
                    self.ptr_ty()
                };
                self.instruction(
                    &[ptr_ty],
                    Instruction::OptionNonNullFromI32,
                    &[AdapterType::NonNull.option_kind(option_kind)],
                );
            }
            Descriptor::RawPointer => {
                self.out_option_sentinel64(AdapterType::U32, option_kind);
            }

            Descriptor::Option(_) | Descriptor::Nullable(_) => bail!(
                "unsupported nested optional return type for calling Rust function from JS: \
                 {arg:?}; only `Nullable<Option<T>>` nests"
            ),
            _ => bail!(
                "unsupported optional argument type for calling JS function from Rust: {arg:?}"
            ),
        }
        Ok(())
    }

    fn outgoing_result(&mut self, arg: &Descriptor) -> Result<(), Error> {
        match arg {
            Descriptor::Externref
            | Descriptor::NamedExternref(_)
            | Descriptor::I8
            | Descriptor::U8
            | Descriptor::I16
            | Descriptor::U16
            | Descriptor::I32
            | Descriptor::U32
            | Descriptor::F32
            | Descriptor::F64
            | Descriptor::I64
            | Descriptor::U64
            | Descriptor::I64AsF64
            | Descriptor::U64AsF64
            | Descriptor::I128
            | Descriptor::U128
            | Descriptor::Boolean
            | Descriptor::Char
            | Descriptor::Enum { .. }
            | Descriptor::StringEnum { .. }
            | Descriptor::DynamicUnion { .. }
            | Descriptor::RustStruct { .. }
            | Descriptor::Ref(_)
            | Descriptor::RefMut(_)
            | Descriptor::CachedString
            | Descriptor::Option(_)
            | Descriptor::Nullable(_)
            | Descriptor::Vector(_)
            | Descriptor::Unit
            | Descriptor::NonNull
            | Descriptor::RawPointer => {
                // We must throw before reading the Ok type, if there is an error. However, the
                // structure of ResultAbi is that the Err value + discriminant come last (for
                // alignment reasons). So the UnwrapResult instruction must come first, but the
                // inputs must be read last.
                //
                // So first, push an UnwrapResult instruction without modifying the inputs list.
                //
                //     []
                //     -------------------------<
                //     UnwrapResult { popped: 2 }
                //
                self.instructions.push(InstructionData {
                    instr: Instruction::UnwrapResult {
                        table_and_drop: None,
                    },
                    stack_change: StackChange::Modified {
                        popped: 2,
                        pushed: 0,
                    },
                });

                // Then push whatever else you were going to do, modifying the inputs and
                // instructions.
                //
                //     [f64, u32, u32]
                //     -------------------------<
                //     UnwrapResult { popped: 2 }
                //     SomeOtherInstruction { popped: 3 }
                //
                // The popped numbers don't add up yet (3 != 5), but they will.
                let len = self.instructions.len();
                self._outgoing(arg)?;

                // check we did not add any deferred calls, because we have undermined the idea of
                // running them unconditionally in a finally {} block. String does this, but we
                // special case it.
                assert!(!self.instructions[len..]
                    .iter()
                    .any(|idata| matches!(idata.instr, Instruction::DeferFree { .. })));

                // Finally, we add the two inputs to UnwrapResult, and everything checks out
                //
                //     [f64, u32, u32, u32, u32]
                //     -------------------------<
                //     UnwrapResult { popped: 2 }
                //     SomeOtherInstruction { popped: 3 }
                //
                self.get(AdapterType::I32);
                self.get(AdapterType::I32);
            }
            Descriptor::String => {
                // fetch the ptr/length ...
                let ptr_ty = self.outgoing_internal_word_ty();
                self.get(ptr_ty.clone());
                self.get(ptr_ty);
                // fetch the err/is_err
                self.get(AdapterType::I32);
                self.get(AdapterType::I32);

                self.instructions.push(InstructionData {
                    instr: Instruction::UnwrapResultString {
                        table_and_drop: None,
                    },
                    stack_change: StackChange::Modified {
                        // 2 from UnwrapResult, 2 from ptr/len
                        popped: 4,
                        // pushes the ptr/len back on
                        pushed: 2,
                    },
                });

                // ... then defer a call to `free` to happen later
                // this will run string's DeferCallCore with the length parameter, but if is_err,
                // then we have never written anything into that, so it is poison. So we'll have to
                // make sure we call it with length 0, which according to __wbindgen_free's
                // implementation is always safe. We do this in UnwrapResultString's
                // implementation.
                let free = self.cx.free()?;
                self.instructions.push(InstructionData {
                    instr: Instruction::DeferFree { free, align: 1 },
                    stack_change: StackChange::Modified {
                        popped: 2,
                        pushed: 2,
                    },
                });

                // ... and then convert it to a string type
                self.instructions.push(InstructionData {
                    instr: Instruction::MemoryToString(self.cx.memory()?),
                    stack_change: StackChange::Modified {
                        popped: 2,
                        pushed: 1,
                    },
                });
                self.output.push(AdapterType::String);
            }

            Descriptor::ClampedU8
            | Descriptor::Function(_)
            | Descriptor::Closure(_)
            | Descriptor::Slice(_)
            | Descriptor::SeqMode(..)
            | Descriptor::Cell(_)
            | Descriptor::Tuple(_)
            | Descriptor::Result(_) => {
                bail!("unsupported Result type for returning from exported Rust function: {arg:?}")
            }
        }
        Ok(())
    }

    fn outgoing_option_ref(
        &mut self,
        mutable: bool,
        arg: &Descriptor,
        option_kind: OptionKind,
    ) -> Result<(), Error> {
        match arg {
            Descriptor::Externref => {
                // If this is `Some` then it's the index, otherwise if it's
                // `None` then it's the index pointing to undefined.
                self.instruction(
                    &[AdapterType::I32],
                    Instruction::TableGet,
                    &[AdapterType::Externref.option_kind(option_kind)],
                );
            }
            Descriptor::NamedExternref(name) => {
                self.instruction(
                    &[AdapterType::I32],
                    Instruction::TableGet,
                    &[AdapterType::NamedExternref(name.clone()).option_kind(option_kind)],
                );
            }
            Descriptor::CachedString => self.cached_string(false)?,
            Descriptor::String | Descriptor::Slice(_) | Descriptor::Vector(_) => {
                let kind = match arg {
                    Descriptor::Slice(cell) | Descriptor::Vector(cell) => {
                        match cell.sequence_cell() {
                            SequenceCell::InPlace(kind) => kind,
                            SequenceCell::Encoded(elem) => {
                                return self.outgoing_encoded_slice(elem, false, Some(option_kind))
                            }
                        }
                    }
                    _ => VectorKind::String,
                };
                let mem = self.cx.memory()?;
                let ptr_ty = self.outgoing_internal_word_ty();
                let mode = match arg {
                    Descriptor::Slice(_) => self.lent_mode(mutable)?,
                    Descriptor::Vector(_) => self.borrowed_vector_mode(mutable)?,
                    _ => self.seq_value,
                };
                self.instruction(
                    &[ptr_ty.clone(), ptr_ty],
                    Instruction::OptionView {
                        kind: kind.clone(),
                        mem,
                        mode,
                        option_kind,
                    },
                    &[AdapterType::Vector(kind).option_kind(option_kind)],
                );
            }
            Descriptor::Ref(d) => {
                self.outgoing_option_ref(mutable, &Self::behind_second_ref(d), option_kind)?
            }
            // `Option<&Option<T>>` crosses as `Option<&T>`: JS has one empty
            // value for both of its empty states.
            Descriptor::Option(d) if option_kind == OptionKind::Option => {
                self.outgoing_option_ref(mutable, d, OptionKind::Option)?
            }
            Descriptor::Option(d) => {
                if option_kind != OptionKind::Nullable {
                    bail!("unsupported nested optional type for calling JS function from Rust: {arg:?}");
                }
                self.outgoing_option_ref(mutable, d, OptionKind::OptionNullable)?
            }
            Descriptor::I8
            | Descriptor::U8
            | Descriptor::I16
            | Descriptor::U16
            | Descriptor::I32
            | Descriptor::U32
            | Descriptor::I64
            | Descriptor::U64
            | Descriptor::I64AsF64
            | Descriptor::U64AsF64
            | Descriptor::I128
            | Descriptor::U128
            | Descriptor::F32
            | Descriptor::F64
            | Descriptor::Boolean
            | Descriptor::Char
            | Descriptor::Enum { .. }
            | Descriptor::StringEnum { .. } => self.outgoing_option(arg, option_kind)?,
            _ => bail!(
                "unsupported optional ref argument type for calling JS function from Rust: {arg:?}"
            ),
        }
        Ok(())
    }

    /// A sequence with encoded cells is a buffer of its elements' cells. JS
    /// reads each element's ABI words from the buffer and decodes them with
    /// the element's own instructions, as for a value of the element type: an
    /// `owned` vector gives its elements, a borrowed slice lends them.
    fn outgoing_encoded_slice(
        &mut self,
        elem: &Descriptor,
        owned: bool,
        optional: Option<OptionKind>,
    ) -> Result<(), Error> {
        // The buffer is freshly encoded whether it gives or lends its
        // elements, so it's freed like an owned vector's.
        if let Some(kind) = elem.typed_cell() {
            let mem = self.cx.memory()?;
            let free = self.cx.free()?;
            let ptr_ty = self.outgoing_internal_word_ty();
            let mode = self.seq_value;
            let (instr, ty) = match optional {
                Some(option_kind) => (
                    Instruction::OptionVectorLoad {
                        kind: kind.clone(),
                        mem,
                        free,
                        mode,
                        option_kind,
                    },
                    AdapterType::Vector(kind).option_kind(option_kind),
                ),
                None => (
                    Instruction::VectorLoad {
                        kind: kind.clone(),
                        mem,
                        free,
                        mode,
                    },
                    AdapterType::Vector(kind),
                ),
            };
            self.instruction(&[ptr_ty.clone(), ptr_ty], instr, &[ty]);
            return Ok(());
        }
        self.outgoing_cells(elem, owned, optional, CellCount::Word)
    }

    /// The buffer of `count` cells that values of `elem` cross in.
    fn outgoing_cells(
        &mut self,
        elem: &Descriptor,
        owned: bool,
        optional: Option<OptionKind>,
        count: CellCount,
    ) -> Result<(), Error> {
        let (layout, elem, ty) = self.outgoing_cell(elem, owned)?;
        let ptr_ty = self.outgoing_internal_word_ty();
        let (ty, words) = match count {
            CellCount::Word => (
                AdapterType::Array(Box::new(ty)),
                vec![ptr_ty.clone(), ptr_ty],
            ),
            CellCount::One => (ty, vec![ptr_ty]),
        };
        let mem = self.cx.memory()?;
        let free = self.cx.free()?;
        self.instruction(
            &words,
            Instruction::EncodedSliceLoad {
                layout,
                elem,
                mem,
                free,
                optional,
                count,
            },
            &[match optional {
                Some(kind) => ty.option_kind(kind),
                None => ty,
            }],
        );
        Ok(())
    }

    /// A value in stored position: its cell, the instructions that lift the
    /// cell's words to it, which are those of a value passed to JS, and the
    /// JS type it's given as. An `owned` value is given, and otherwise lent.
    fn outgoing_cell(
        &mut self,
        elem: &Descriptor,
        owned: bool,
    ) -> Result<(CellLayout, Vec<InstructionData>, AdapterType), Error> {
        if let Descriptor::Tuple(parts) = elem {
            if !owned {
                bail!("a lent tuple isn't supported: {elem:?}")
            }
            return self.outgoing_tuple_cell(parts);
        }
        let mut decode = InstructionBuilder {
            input: Vec::new(),
            output: Vec::new(),
            instructions: Vec::new(),
            cx: &mut *self.cx,
            // The words are read from the cell onto the stack, not fetched
            // as arguments. This also types a pointer word as the `f64` that
            // `WasmWord` is in memory on memory64, so the words' layout
            // matches the Rust ABI type in the cell.
            return_position: true,
            returned: self.returned,
            stored: true,
            seq_value: SeqValue::View,
        };
        if owned {
            decode._outgoing(elem)?;
        } else {
            // `&[&T]` lends its elements as `&[T]` does.
            let elem = match elem {
                Descriptor::Ref(d) => &**d,
                d => d,
            };
            decode.outgoing_ref(false, elem)?;
        }
        // A cell holds one value, in at least one word.
        if decode.output.len() != 1 || decode.input.is_empty() {
            bail!("unsupported slice element type for calling JS function from Rust: {elem:?}")
        }
        let InstructionBuilder {
            input: words,
            mut output,
            instructions,
            ..
        } = decode;
        Ok((CellLayout::Words(words), instructions, output.remove(0)))
    }

    /// A tuple's cell is the record of its parts' cells, each
    /// lifted by the part's own instructions. Each part's words are rolled
    /// up from the bottom of what is left of the cell's, past the parts
    /// already lifted, and the parts are then joined into an array.
    fn outgoing_tuple_cell(
        &mut self,
        parts: &[Descriptor],
    ) -> Result<(CellLayout, Vec<InstructionData>, AdapterType), Error> {
        let n = parts.len();
        let mut cells = Vec::with_capacity(n);
        for part in parts {
            cells.push(self.outgoing_cell(part, true)?);
        }
        let mut remaining: usize = cells.iter().map(|(layout, ..)| layout.words().len()).sum();
        let mut layouts = Vec::with_capacity(n);
        let mut tys = Vec::with_capacity(n);
        let mut instructions = Vec::new();
        for (k, (layout, part, ty)) in cells.into_iter().enumerate() {
            let count = layout.words().len();
            let depth = remaining + k;
            instructions.push(InstructionData {
                instr: Instruction::Roll { depth, count },
                stack_change: StackChange::Modified {
                    popped: depth,
                    pushed: depth,
                },
            });
            remaining -= count;
            instructions.extend(part);
            layouts.push(layout);
            tys.push(ty);
        }
        instructions.push(InstructionData {
            instr: Instruction::TupleJoin { n },
            stack_change: StackChange::Modified {
                popped: n,
                pushed: 1,
            },
        });
        Ok((
            CellLayout::Record(layouts),
            instructions,
            AdapterType::Tuple(tys),
        ))
    }

    fn outgoing_string_enum(&mut self, name: &str) {
        self.instruction(
            &[AdapterType::I32],
            Instruction::WasmToStringEnum {
                name: name.to_string(),
            },
            &[AdapterType::StringEnum(name.to_string())],
        );
    }

    fn outgoing_dynamic_union(&mut self, name: &str) -> Result<(), Error> {
        // Dynamic unions use the JsValue ABI (externref).
        self.instruction(
            &[AdapterType::I32],
            Instruction::ExternrefLoadOwned {
                table_and_drop: None,
            },
            &[AdapterType::DynamicUnion(name.to_string())],
        );
        Ok(())
    }

    fn outgoing_i32(&mut self, output: AdapterType) {
        let instr = Instruction::WasmToInt32 {
            unsigned_32: output == AdapterType::U32 || output == AdapterType::NonNull,
        };
        self.instruction(&[AdapterType::I32], instr, &[output]);
    }
    fn outgoing_i64(&mut self, output: AdapterType) {
        let instr = Instruction::WasmToInt64 {
            unsigned: output == AdapterType::U64,
        };
        self.instruction(&[AdapterType::I64], instr, &[output]);
    }
    fn outgoing_f64(&mut self) {
        self.get(AdapterType::F64);
        self.output.push(AdapterType::F64);
    }

    fn cached_string(&mut self, owned: bool) -> Result<(), Error> {
        let mem = self.cx.memory()?;
        let free = self.cx.free()?;
        let ptr_ty = self.outgoing_internal_word_ty();
        self.instruction(
            &[ptr_ty.clone(), ptr_ty],
            Instruction::CachedStringLoad {
                owned,
                mem,
                free,
                table: None,
            },
            &[AdapterType::String],
        );
        Ok(())
    }

    fn option_native(&mut self, signed: bool, ty: ValType, kind: OptionKind) {
        let adapter_ty = AdapterType::from_wasm(ty).unwrap();
        self.instruction(
            &[AdapterType::I32, adapter_ty.clone()],
            Instruction::ToOptionNative { signed, ty, kind },
            &[adapter_ty.option_kind(kind)],
        );
    }

    fn out_option_sentinel32(&mut self, ty: AdapterType, kind: OptionKind) {
        self.instruction(
            &[AdapterType::I32],
            Instruction::OptionU32Sentinel { kind },
            &[ty.option_kind(kind)],
        );
    }

    fn out_option_sentinel64(&mut self, ty: AdapterType, kind: OptionKind) {
        self.instruction(
            &[AdapterType::F64],
            Instruction::OptionF64Sentinel { kind },
            &[ty.option_kind(kind)],
        );
    }

    /// The mode a lent numeric sequence reaches JS in. Only the argument
    /// itself is a view: one that a cell holds is copied, as nothing ties
    /// the value holding it to what lent it.
    fn lent_mode(&self, mutable: bool) -> Result<SeqValue, Error> {
        if !self.stored {
            return Ok(self.seq_value);
        }
        if mutable {
            bail!("a `&mut [T]` can't be an element: JS would receive a copy, whose writes never reach it");
        }
        Ok(match self.seq_value {
            SeqValue::View => SeqValue::Copy,
            mode => mode,
        })
    }

    /// What a reference behind another reference lends. A slice there is no
    /// longer the argument itself: the reference to it is a sized type as a
    /// borrowed vector is, so it's read as one.
    fn behind_second_ref(arg: &Descriptor) -> Cow<'_, Descriptor> {
        match arg {
            Descriptor::Slice(elem) => Cow::Owned(Descriptor::Vector(elem.clone())),
            arg => Cow::Borrowed(arg),
        }
    }

    /// The mode a borrowed numeric vector reaches JS in. Only the unsized
    /// `&[T]` is a view: a borrowed vector is a sized type, which a generic
    /// `&T` can pass to JS that keeps it, so it's read as the vector is, by
    /// copy, with nothing freed.
    fn borrowed_vector_mode(&self, mutable: bool) -> Result<SeqValue, Error> {
        Ok(match self.lent_mode(mutable)? {
            SeqValue::View => SeqValue::Copy,
            mode => mode,
        })
    }

    fn outgoing_internal_word_ty(&self) -> AdapterType {
        if self.return_position && self.cx.memory64() {
            AdapterType::F64
        } else {
            self.ptr_ty()
        }
    }
}

#[test]
fn closure_word_descriptor_uses_number_abi_on_memory64() {
    assert_eq!(closure_word_descriptor(true), Descriptor::I64AsF64);
    assert_eq!(closure_word_descriptor(false), Descriptor::I32);
}
