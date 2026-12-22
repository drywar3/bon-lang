use std::path::{Path, PathBuf};

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceId(pub usize);

#[derive(Debug, Clone)]
pub struct SourceFile
{
    path: PathBuf,
    canon_path: PathBuf,
    content: String,
    line_starts: Vec<usize>,
}

impl SourceFile
{
    pub fn new(path: PathBuf, canon_path: PathBuf, content: String) -> Self {
        let mut src = Self{
            path,
            canon_path,
            content,
            line_starts: Vec::new(),
        };

        src.line_starts.push(0);
        for (i, ch) in src.content.chars().enumerate() {
            if ch == '\n' {
                src.line_starts.push(i + 1);
            }
        }

        src
    }

    pub fn path(&self) -> &Path { return &self.path; }
    pub fn canon_path(&self) -> &Path { return &self.canon_path; }
    pub fn content<'a>(&'a self) -> &'a str { return &self.content; }
}
