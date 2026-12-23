# nova-wasm

Lightweight, zero-dependency WebAssembly stack-based virtual machine and runtime primitives in pure Rust (2024 edition).

[![License: Apache 2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)

## Exported API

- **Execution**: `VirtualMachine`, `CallFrame`, `ValueStack`, `Instruction`, `Value`, `Trap`
- **Modules & Functions**: `ModuleInstance`, `CompiledFunction`, `FuncType`, `ValType`, `ExportEntry`, `ExportKind`, `HostRegistry`
- **State**: `LinearMemory` (64 KiB pages, checked bounds & bulk `memory_fill`/`memory_copy`), `TableInstance` (with checked `grow`), `GlobalVariable`
- **Control & Metering**: `ControlFrame`, `BlockType`, `GasMeter`, `ExecutionProfile`
- **Constants**: `WASM_MAGIC` (`\0asm`), `WASM_VERSION` (`[1, 0, 0, 0]`)
- **Helpers**:
  - `float_ops`: `f32_to_bits`, `f32_from_bits`, `f64_to_bits`, `f64_from_bits`
  - `i64_ops`: `i64_add`, `i64_sub`, `i64_mul`, `i64_and`, `i64_or`, `i64_xor`, `i64_shl`, `i64_shr_s`

## Current Scope

This crate currently implements an in-memory IR/instruction VM (`i32` arithmetic, bitwise, comparisons, `i32.load`/`i32.store`, locals/globals, `br`/`br_if`/`return`, and gas metering) plus supporting runtime types. It does **not** yet include a binary `.wasm` / LEB128 decoder or validator, and `Instruction::Call` is currently a no-op.

## Usage

```rust
use nova_wasm::*;

let vm = VirtualMachine::new(1, 1000);
let mut instance = ModuleInstance::new(vm);

let func = CompiledFunction::new(
    FuncType {
        params: vec![ValType::I32, ValType::I32],
        results: vec![ValType::I32],
    },
    0,
    vec![
        Instruction::LocalGet(0),
        Instruction::LocalGet(1),
        Instruction::I32Add,
        Instruction::Return,
    ],
);

let idx = instance.add_function(func);
instance.export_function("add", idx);

let res = instance.invoke("add", &[Value::I32(19), Value::I32(23)]).unwrap();
assert_eq!(res, Some(Value::I32(42)));
```

## Test

```bash
cargo check --all-targets
cargo test
```

## License

Apache 2.0 © [n1khy](https://github.com/n1khy)
