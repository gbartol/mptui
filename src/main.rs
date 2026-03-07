use std::{env, process};

mod player;
mod app;
use crate::app::App;

fn main() -> color_eyre::Result<()> {
    // collect args
    let args: Vec<String> = env::args().collect();

    // let config = Args::build(&args).unwrap_or_else(|err| {
    //     eprintln!("Problem parsing arguments: {err}");
    //     process::exit(1);
    // });

    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::new(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    }).run(terminal);
    ratatui::restore();
    result
}
