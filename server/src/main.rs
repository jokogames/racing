//! The server's program: everything is in the library, which the game played alone uses too.

fn main() -> anyhow::Result<()> {
    racing_server::online::serve()
}
