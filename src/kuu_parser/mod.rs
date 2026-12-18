mod parse;
mod read;

pub fn run() -> std::io::Result<()> {
    let parser = parse::KuuParser::new();
    read::KuuInput::new().run(|input| parser.run(input))
}
