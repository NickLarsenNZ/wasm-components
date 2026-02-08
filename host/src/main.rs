use wasmtime_wasi::{ResourceTable, WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView};

wasmtime::component::bindgen!({
    world: "my-world",
    path: "../wit",
});

struct HostState {
    ctx: WasiCtx,
    table: ResourceTable,
}

impl WasiView for HostState {
    fn ctx(&mut self) -> wasmtime_wasi::WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.ctx,
            table: &mut self.table,
        }
    }
}

#[tokio::main]
async fn main() -> wasmtime::Result<()> {
    let engine = wasmtime::Engine::default();
    let component = wasmtime::component::Component::from_file(
        &engine,
        "target/wasm32-wasip2/debug/wasm_component_guest.wasm",
    )?;

    let mut linker = wasmtime::component::Linker::new(&engine);

    // Link WASI (for wasi:io/error, et al)
    wasmtime_wasi::p2::add_to_linker_sync(&mut linker)?;

    let mut store = wasmtime::Store::new(
        &engine,
        HostState {
            ctx: WasiCtxBuilder::new()
                .inherit_stdout()
                .inherit_stderr()
                .build(),
            table: ResourceTable::new(),
        },
    );

    let my_world = MyWorld::instantiate(&mut store, &component, &linker)?;
    let res = my_world.call_hello_world(&mut store)?;
    println!("{res}");
    Ok(())
}
