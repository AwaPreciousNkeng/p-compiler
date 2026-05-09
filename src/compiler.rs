use std::fs::File;
use crate::cprocess::compile_process_create;

pub struct CompileProcess {
    pub flags: i32,
    pub cfile: CompileProcessInputFile
}

pub enum CompileStatus {
    Success,
    Failure
}
pub struct CompileProcessInputFile {
    pub fp: File,
    pub abs_path: String,
    pub ofile: File
}
pub fn compile_file(file_name: &str, out_filename: Option<&str>, flags: i32) -> CompileStatus {
    let process = match compile_process_create(file_name, out_filename, flags) {
        Ok(process) => process,
        Err(_) => {
            return CompileStatus::Failure
        }
    };
    //perform lexical analysis

    //perform parsing

    //perform code generation ...

    CompileStatus::Success
}