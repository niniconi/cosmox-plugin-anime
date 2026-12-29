#[path = "build/ui/mod.rs"]
mod ui;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    ui::generate()
}
