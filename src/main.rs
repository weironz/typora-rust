use tracing::{info, Level};

fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(Level::DEBUG)
        .init();

    info!("Starting {} v{}", typora_rust::NAME, typora_rust::VERSION);

    // Run the GUI application
    typora_rust::gui::run()
}
