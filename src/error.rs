pub enum ProgramError {
    ScannerError { line: usize, message: String },
    NotImplemented,
}
