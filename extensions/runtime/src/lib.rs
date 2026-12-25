//! Host ABI for import-free Blood extensions. Only the compiled module survives a call.

mod setup;
mod voice;

use std::{collections::BTreeMap, panic::catch_unwind, sync::Mutex};
use wasmi::{
    CompilationMode, Config, EnforcedLimits, Engine, ExternType, FuncType, Instance, Module, Store,
    StoreLimitsBuilder, TrapCode,
    ValType::I32,
    errors::{ErrorKind, InstantiationError},
};

const MODULE_BYTES: usize = 1024 * 1024;
const MEMORY_BYTES: usize = 8 * 1024 * 1024;
const IO_BYTES: usize = 4096;
const FUEL: u64 = 1_000_000;

#[repr(i32)]
enum Error {
    Invalid = -1,
    Limit = -2,
    Trap = -3,
    Reply = -4,
    Other = -5,
}

impl From<wasmi::Error> for Error {
    fn from(err: wasmi::Error) -> Self {
        use InstantiationError::*;
        match err.as_trap_code() {
            Some(
                TrapCode::OutOfFuel | TrapCode::GrowthOperationLimited | TrapCode::StackOverflow,
            ) => Self::Limit,
            Some(_) => Self::Trap,
            None => match err.kind() {
                ErrorKind::UserLimits(_)
                | ErrorKind::ImplementationLimits(_)
                | ErrorKind::Instantiation(
                    TooManyTables
                    | TooManyMemories
                    | FailedToInstantiateMemory(_)
                    | FailedToInstantiateTable(_),
                ) => Self::Limit,
                _ => Self::Invalid,
            },
        }
    }
}

fn compile(bytes: &[u8]) -> Result<Module, Error> {
    let mut config = Config::default();
    config
        .consume_fuel(true)
        // Avoid charging translation to the first caller's fuel budget.
        .compilation_mode(CompilationMode::Eager)
        .ignore_custom_sections(true)
        .enforced_limits(EnforcedLimits::strict());
    let module = Module::new(&Engine::new(&config), bytes)?;
    let function = |name, signature| matches!(module.get_export(name), Some(ExternType::Func(ty)) if ty == signature);
    if module.imports().next().is_some()
        || !matches!(module.get_export("memory"), Some(ExternType::Memory(_)))
        || !function("blood_alloc", FuncType::new([I32; 2], [I32]))
        || !function("kea_v3", FuncType::new([I32; 4], [I32]))
        || (module.get_export("__wasm_call_ctors").is_some()
            && !function("__wasm_call_ctors", FuncType::new([], [])))
    {
        return Err(Error::Invalid);
    }
    Ok(module)
}

fn execute(module: &Module, request: &[u8], cap: usize) -> Result<Vec<u8>, Error> {
    let limits = StoreLimitsBuilder::new()
        .memory_size(MEMORY_BYTES)
        .memories(1)
        .tables(1)
        .table_elements(4096)
        .trap_on_grow_failure(true)
        .build();
    let mut store = Store::new(module.engine(), limits);
    store.limiter(|limits| limits);
    store.set_fuel(FUEL)?; // Instance::new runs the start function.
    let guest = Instance::new(&mut store, module, &[])?;
    if let Some(ctors) = guest.get_func(&store, "__wasm_call_ctors") {
        ctors.typed::<(), ()>(&store)?.call(&mut store, ())?;
    }
    let memory = guest.get_memory(&store, "memory").ok_or(Error::Invalid)?;
    let alloc = guest.get_typed_func::<(i32, i32), i32>(&store, "blood_alloc")?;
    let run = guest.get_typed_func::<(i32, i32, i32, i32), i32>(&store, "kea_v3")?;

    // Two disjoint aligned slices. Dropping the store frees both, even on a trap.
    let ptr = alloc.call(&mut store, ((2 * IO_BYTES) as i32, 16))?;
    if ptr == 0 {
        return Err(Error::Limit);
    }
    if ptr < 0 || ptr as usize + 2 * IO_BYTES > memory.data_size(&store) {
        return Err(Error::Invalid);
    }
    let out = ptr + IO_BYTES as i32;
    memory
        .write(&mut store, ptr as usize, request)
        .map_err(|_| Error::Invalid)?;
    let len = run.call(&mut store, (ptr, request.len() as i32, out, cap as i32))?;
    if len < 0 || len as usize > cap {
        return Err(Error::Reply);
    }
    let start = out as usize;
    Ok(memory.data(&store)[start..start + len as usize].to_vec())
}

struct Registry {
    last: i64,
    modules: BTreeMap<i64, Module>,
}

static REGISTRY: Mutex<Registry> = Mutex::new(Registry {
    last: 0,
    modules: BTreeMap::new(),
});

fn guard<T: From<i32>>(f: impl FnOnce() -> Result<T, Error> + std::panic::UnwindSafe) -> T {
    catch_unwind(f)
        .unwrap_or(Err(Error::Other))
        .unwrap_or_else(|e| T::from(e as i32))
}

/// Load a module and return a positive handle to release with `kea_drop`.
///
/// # Safety
/// `wasm` must be readable for `n` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kea_load(wasm: *const u8, n: usize) -> i64 {
    guard(|| {
        if n > MODULE_BYTES {
            return Err(Error::Limit);
        }
        if wasm.is_null() {
            return Err(Error::Invalid);
        }
        let module = compile(unsafe { std::slice::from_raw_parts(wasm, n) })?;
        let mut registry = REGISTRY.lock().map_err(|_| Error::Other)?;
        let id = registry.last.checked_add(1).ok_or(Error::Other)?;
        registry.last = id;
        registry.modules.insert(id, module);
        Ok(id)
    })
}

/// Load the Usage guest embedded at build time, with the same lifetime as kea_load.
#[cfg(feature = "bundled-guests")]
#[unsafe(no_mangle)]
pub extern "C" fn kea_usage_load() -> i64 {
    let wasm = include_bytes!("../../usage.wasm");
    // The embedded bytes are valid for the entire process lifetime.
    unsafe { kea_load(wasm.as_ptr(), wasm.len()) }
}

#[cfg(feature = "bundled-guests")]
#[unsafe(no_mangle)]
pub extern "C" fn kea_voice_load() -> i64 {
    let wasm = include_bytes!("../../voice.wasm");
    // Like Usage, only load a copy embedded at build time.
    unsafe { kea_load(wasm.as_ptr(), wasm.len()) }
}

#[cfg(feature = "bundled-guests")]
#[unsafe(no_mangle)]
pub extern "C" fn kea_compaction_load() -> i64 {
    let wasm = include_bytes!("../../compaction.wasm");
    // The embedded bytes are valid for the entire process lifetime.
    unsafe { kea_load(wasm.as_ptr(), wasm.len()) }
}

/// Return the number of reply bytes written, or a negative code without writing.
///
/// # Safety
/// `req` must be readable for `len` bytes and `out` writable for `cap` bytes.
/// Either may be null if its corresponding length is zero.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kea_call(
    handle: i64,
    req: *const u8,
    len: usize,
    out: *mut u8,
    cap: usize,
) -> i32 {
    guard(|| {
        if len > IO_BYTES || cap > IO_BYTES {
            return Err(Error::Limit);
        }
        if (req.is_null() && len != 0) || (out.is_null() && cap != 0) {
            return Err(Error::Other);
        }
        let request = if len == 0 {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(req, len) }
        };
        // Release the lock before running any guest code.
        let module = REGISTRY
            .lock()
            .map_err(|_| Error::Other)?
            .modules
            .get(&handle)
            .cloned()
            .ok_or(Error::Other)?;
        let reply = execute(&module, request, cap)?;
        if !reply.is_empty() {
            unsafe { std::ptr::copy_nonoverlapping(reply.as_ptr(), out, reply.len()) };
        }
        Ok(reply.len() as i32)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn kea_drop(handle: i64) {
    let _ = catch_unwind(|| {
        if let Ok(mut registry) = REGISTRY.lock() {
            registry.modules.remove(&handle);
        }
    });
}

#[cfg(test)]
mod tests;
