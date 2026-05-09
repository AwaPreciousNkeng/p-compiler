use std::fs::File;
use std::io;
use crate::compiler::{CompileProcess, CompileProcessInputFile};

pub fn compile_process_create(filename: &str, filename_out: Option<&str>, flags: i32) -> io::Result<CompileProcess> {
    let file = File::open(filename)?;

    let out_file = match filename_out {
        Some(path) => File::create(path)?,
        None => return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "missing output file",
        )),
    };

    Ok(CompileProcess {
        flags,
        cfile: CompileProcessInputFile {
            fp: file,
            abs_path: filename.to_string(),
            ofile: out_file,
        },
    })
}
