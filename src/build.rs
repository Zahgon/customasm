use std::process::Command;

fn main()
{
    println!(
        "cargo:rustc-env=CUSTOMASM_VERSION=v{}",
        env!("CARGO_PKG_VERSION"));
        
    println!(
        "cargo:rustc-env=CUSTOMASM_TARGET={}",
        std::env::var("TARGET").unwrap());

    generate_git_info();
    generate_std();
    generate_tests();
}

pub fn generate_git_info()
{ panic!("STUB: not implemented") }

fn run_command_and_get_output(
    command: &mut std::process::Command)
    -> Result<String, ()>
{ panic!("STUB: not implemented") }

fn generate_std()
{ panic!("STUB: not implemented") }

fn generate_std_from_folder(
    f: &mut dyn std::io::Write,
    folder: &std::path::Path,
    relative_path: &str)
{ panic!("STUB: not implemented") }

fn generate_tests()
{ panic!("STUB: not implemented") }

fn generate_tests_from_folder(
    f: &mut dyn std::io::Write,
    folder: &std::path::Path,
    test_name: &str)
{ panic!("STUB: not implemented") }