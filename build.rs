fn main() {
    // Only `src/`: scanning the crate root also walks `target/`, which races
    // with other builds writing there.
    lalrpop::Configuration::new()
        .use_cargo_dir_conventions()
        .process()
        .unwrap();
}
