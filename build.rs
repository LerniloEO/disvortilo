use std::collections::HashSet;
use std::env;
use std::fs;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data_dir = PathBuf::from("data");
    println!("cargo:rerun-if-changed={}", data_dir.display());

    let mut source_paths = fs::read_dir(&data_dir)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    source_paths.retain(|path| {
        path.extension()
            .is_some_and(|extension| extension == "list")
    });
    source_paths.sort();

    let output_path =
        PathBuf::from(env::var_os("OUT_DIR").ok_or("OUT_DIR not set")?).join("lists.rs");
    let mut output = BufWriter::new(File::create(output_path)?);

    for source_path in source_paths {
        println!("cargo:rerun-if-changed={}", source_path.display());
        let source = fs::read_to_string(&source_path)?;
        let mut seen = HashSet::new();
        let mut entries = Vec::new();

        for (index, line) in source.lines().enumerate() {
            let entry = line
                .split_once('#')
                .map_or(line, |(content, _)| content)
                .trim();

            if entry.is_empty() {
                continue;
            }

            if !seen.insert(entry.to_owned()) {
                panic!(
                    "Duplicate entry '{}' in {} at line {}",
                    entry,
                    source_path.display(),
                    index + 1
                );
            }

            entries.push(entry.to_owned());
        }

        let mut builder = phf_codegen::Set::new();
        for entry in &entries {
            builder.entry(entry);
        }

        let name = source_path
            .file_stem()
            .ok_or("list file has no name")?
            .to_string_lossy()
            .to_ascii_uppercase();
        writeln!(
            output,
            "pub static {name}: phf::Set<&'static str> = {};",
            builder.build()
        )?;
    }

    Ok(())
}
