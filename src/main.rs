mod kuu_parser;
mod kuu_env;

fn main()  {

    
    let config = kuu_env::env::KuuEnv::new();

    println!("{:#?}", config);
    kuu_parser::run();

}
