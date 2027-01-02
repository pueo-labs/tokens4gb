//! `cargo t4`, the maker tools of this kit. See `src/t4/mod.rs`.

#[path = "../t4/mod.rs"]
mod t4;

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|word| word.to_string_lossy().into_owned())
        .collect();
    t4::main(&args)
}
