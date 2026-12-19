mod kuu_built;
mod kuu_env;
mod kuu_parser;

fn main() {
    let variables = kuu_env::env::get_env();
    for variable in variables {
        println!("  {}: {}", variable.key, variable.value);
    }
    if let Err(error) = kuu_parser::run() {
        eprintln!("Shell error: {error}");
    }
}
