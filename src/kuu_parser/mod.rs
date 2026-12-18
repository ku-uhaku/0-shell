mod parser;

pub use parser::KuuParser;

pub fn run() -> std::io::Result<()> {
    KuuParser::new().run()
}
