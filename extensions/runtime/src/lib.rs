//! Host ABI for WIT reducers. Only the Blood bridge may commit state or grant effects.
mod setup;
mod voice;
mod wire;

use std::{
    collections::BTreeMap,
    panic::catch_unwind,
    sync::{Arc, Mutex},
};
use wasmtime::{
    Config, Engine, ResourceLimiter, Store, StoreLimits, StoreLimitsBuilder, Trap,
    component::{Component, Linker, ResourceTable},
};
use wasmtime_wasi::{WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView};

wasmtime::component::bindgen!({
    path: "../wit",
    world: "extension",
    additional_derives: [serde::Serialize, serde::Deserialize],
});
use exports::kea::extension::reducer::{Reply, Request};

const MODULE_BYTES: usize = 64 * 1024 * 1024;
const IO_BYTES: usize = 4096;
// Leave room for a full base64 state and the rest of the 4 KiB request.
const MAX_GUESTS: usize = 16;
const GUEST_ID_BYTES: usize = 48;
const FUEL: u64 = 100_000_000;

#[derive(Debug)]
#[repr(i32)]
enum Error {
    Invalid = -1,
    Limit = -2,
    Trap = -3,
    Reply = -4,
    Other = -5,
}

impl Error {
    fn guest(err: wasmtime::Error, fallback: Self) -> Self {
        match err.downcast_ref::<Trap>() {
            Some(Trap::OutOfFuel | Trap::StackOverflow | Trap::AllocationTooLarge) => Self::Limit,
            Some(Trap::InvalidDiscriminant | Trap::ListOutOfBounds | Trap::StringOutOfBounds) => {
                Self::Reply
            }
            Some(_) => Self::Trap,
            None if err.is::<wasmtime_wasi::I32Exit>() => Self::Trap,
            None => fallback,
        }
    }
}

struct Sandbox {
    limits: StoreLimits,
    wasi: WasiCtx,
    table: ResourceTable,
}

// StoreLimits reports growth traps as untyped errors. Tag them at the
// source so a malformed canonical-ABI result isn't mistaken for a limit.
impl ResourceLimiter for Sandbox {
    fn memory_growing(
        &mut self,
        current: usize,
        desired: usize,
        max: Option<usize>,
    ) -> wasmtime::Result<bool> {
        self.limits
            .memory_growing(current, desired, max)
            .map_err(|_| Trap::AllocationTooLarge.into())
    }
    fn table_growing(
        &mut self,
        current: usize,
        desired: usize,
        max: Option<usize>,
    ) -> wasmtime::Result<bool> {
        self.limits
            .table_growing(current, desired, max)
            .map_err(|_| Trap::AllocationTooLarge.into())
    }
    fn memory_grow_failed(&mut self, _: wasmtime::Error) -> wasmtime::Result<()> {
        Err(Trap::AllocationTooLarge.into())
    }
    fn table_grow_failed(&mut self, _: wasmtime::Error) -> wasmtime::Result<()> {
        Err(Trap::AllocationTooLarge.into())
    }
    fn memories(&self) -> usize {
        self.limits.memories()
    }
    fn tables(&self) -> usize {
        self.limits.tables()
    }
    fn instances(&self) -> usize {
        self.limits.instances()
    }
}

impl WasiView for Sandbox {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

struct Guest {
    pre: ExtensionPre<Sandbox>,
    wasi: bool,
    live: Option<(Store<Sandbox>, Extension)>,
}

impl Guest {
    fn load(bytes: &[u8]) -> Result<Self, Error> {
        let engine = Engine::new(Config::new().consume_fuel(true)).map_err(|_| Error::Other)?;
        let component = Component::from_binary(&engine, bytes).map_err(|_| Error::Invalid)?;
        let wasi = component.component_type().imports(&engine).len() != 0;
        let mut linker = Linker::new(&engine);
        if wasi {
            // This is the entire import namespace. Unresolved names and wrong
            // signatures fail pre-instantiation; no fallback definitions.
            wasmtime_wasi::p2::add_to_linker_sync(&mut linker).map_err(|_| Error::Other)?;
        }
        let pre = linker
            .instantiate_pre(&component)
            .and_then(ExtensionPre::new)
            .map_err(|_| Error::Invalid)?;
        let mut guest = Self {
            pre,
            wasi,
            live: None,
        };
        guest.live = Some(guest.start()?);
        Ok(guest)
    }

    fn start(&self) -> Result<(Store<Sandbox>, Extension), Error> {
        // StoreLimits caps each memory, so allow only one per store.
        let memory_mib = if self.wasi { 128 } else { 8 };
        let limits = StoreLimitsBuilder::new()
            .memory_size(memory_mib * 1024 * 1024)
            .memories(1)
            .instances(128)
            .tables(8)
            .table_elements(if self.wasi { 131_072 } else { 4096 })
            .trap_on_grow_failure(true)
            .build();
        let mut table = ResourceTable::new();
        table.set_max_capacity(1024);
        let mut store = Store::new(
            self.pre.engine(),
            Sandbox {
                limits,
                table,
                wasi: WasiCtxBuilder::new().build(),
            },
        );
        store.limiter(|s| s);
        store.set_fuel(FUEL).map_err(|_| Error::Other)?; // Also bound core start functions.
        let instance = self
            .pre
            .instantiate(&mut store)
            .map_err(|err| Error::guest(err, Error::Limit))?;
        Ok((store, instance))
    }

    fn call(&mut self, req: &Request) -> Result<Reply, Error> {
        // Once a component traps it may not be re-entered. Reuse only on
        // normal return (including a reducer's typed error).
        let (mut store, instance) = match self.live.take() {
            Some(live) => live,
            None => self.start()?,
        };
        store.set_fuel(FUEL).map_err(|_| Error::Other)?;
        let reply = instance
            .kea_extension_reducer()
            .call_handle(&mut store, req)
            .map_err(|err| Error::guest(err, Error::Reply))?;
        self.live = Some((store, instance));
        reply.map_err(|_| Error::Reply)
    }
}

struct Registry {
    last: i64,
    guests: BTreeMap<i64, Arc<Mutex<Guest>>>,
}

static REGISTRY: Mutex<Registry> = Mutex::new(Registry {
    last: 0,
    guests: BTreeMap::new(),
});

fn guard<T: From<i32>>(f: impl FnOnce() -> Result<T, Error> + std::panic::UnwindSafe) -> T {
    catch_unwind(f)
        .unwrap_or(Err(Error::Other))
        .unwrap_or_else(|e| T::from(e as i32))
}

/// Load a component and return a positive handle to release with `kea_drop`.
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
        let guest = Guest::load(unsafe { std::slice::from_raw_parts(wasm, n) })?;
        let mut registry = REGISTRY.lock().map_err(|_| Error::Other)?;
        let id = registry.last.checked_add(1).ok_or(Error::Other)?;
        registry.last = id;
        registry.guests.insert(id, Arc::new(Mutex::new(guest)));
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
        let guest = REGISTRY
            .lock()
            .map_err(|_| Error::Other)?
            .guests
            .get(&handle)
            .cloned()
            .ok_or(Error::Other)?;
        let request = wire::decode(request)?;
        let reply = guest.lock().map_err(|_| Error::Other)?.call(&request)?;
        let reply = wire::encode(reply, cap)?;
        if !reply.is_empty() {
            unsafe { std::ptr::copy_nonoverlapping(reply.as_ptr(), out, reply.len()) };
        }
        Ok(reply.len() as i32)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn kea_drop(handle: i64) {
    let _ = catch_unwind(|| {
        let Ok(mut registry) = REGISTRY.lock() else {
            return;
        };
        let guest = registry.guests.remove(&handle);
        drop(registry);
        drop(guest);
    });
}

#[cfg(test)]
mod tests;
