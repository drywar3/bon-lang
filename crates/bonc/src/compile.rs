use std::collections::HashMap;
use std::path::PathBuf;
use std::str::FromStr;

use bon_ast::program::Program;
use bon_ast::nodes::Node;
use bon_common::source::{SourceFile, SourceId};
use bon_common::allocator::Allocator;
use bon_diagnostic::DiagnosticEngine;
use bon_parser::Parser;
use bon_target::Target;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProgramId(pub usize);

#[derive(Debug, Clone)]
pub struct Context<'a> {
    pub target_spec: Target,
    loaded_programs: Vec<Program>,
    sources: SourceManager,
    diagnostics: DiagnosticEngine,
    pub nodes: Allocator<Node<'a>>,
}

#[derive(Debug, Clone)]
pub struct SourceManager {
    paths: HashMap<PathBuf, SourceId>,
    sources: Vec<SourceFile>,
}

impl<'a> Context<'a> {
    pub fn new() -> Result<Self, String> {
        Ok(Context {
            target_spec: Target::from_triple(get_host_triple())
                .map_err(|error| error.to_string())?,
            sources: SourceManager::new(),
            loaded_programs: Vec::new(),
            diagnostics: DiagnosticEngine::new(10, 10),
            nodes: Allocator::new(),
        })
    }

    pub fn compile_module_to_program(&'a mut self, path: &str) -> Option<ProgramId> {
        {
            if let Some(id) = self.sources.get_id_of_source_file_at_path(path) {
                for (i, ref program) in self.loaded_programs.iter().enumerate() {
                    if program.id == id {
                        return Some(ProgramId(i));
                    }
                }
            }
        }

        let source_id = self.sources.open_source_file(path).ok()?;
        let content = self.sources.get_content(source_id)?;
        let program = {
            let mut program = Program {
                id: source_id,
                nodes: Vec::new(),
            };

            let mut parser = Parser::new(content, source_id, &mut program, &mut self.nodes, &mut self.diagnostics);
            if let Some(_) = parser.parse() {
                program
            } else {
                return None;
            }
        };

        let id = ProgramId(self.loaded_programs.len());
        self.loaded_programs.push(program);
        Some(id)
    }
}

impl SourceManager {
    pub fn new() -> Self {
        Self {
            paths: HashMap::new(),
            sources: Vec::new(),
        }
    }

    pub fn has_source_file(&self, path: &str) -> bool {
        let Ok(canon) = std::fs::canonicalize(path) else {
            return false;
        };
        return self.paths.contains_key(&canon);
    }

    pub fn get_source_file_at_path<'src>(&'src self, path: &str) -> Option<&'src SourceFile> {
        let Ok(canon) = std::fs::canonicalize(path) else {
            return None;
        };
        if let Some(id) = self.paths.get(&canon) {
            self.sources.get((*id).0)
        } else {
            None
        }
    }

    pub fn get_id_of_source_file_at_path(&self, path: &str) -> Option<SourceId> {
        let Ok(canon) = std::fs::canonicalize(path) else {
            return None;
        };
        self.paths.get(&canon).map(|x| *x)
    }

    pub fn open_source_file(&mut self, path: &str) -> Result<SourceId, std::io::Error> {
        if let Some(id) = self.get_id_of_source_file_at_path(path) {
            return Ok(id);
        }
        let canon_path: PathBuf = std::fs::canonicalize(path)?;
        let path = PathBuf::from_str(path).unwrap();
        let content = std::fs::read_to_string(&path)?;
        let new_source = SourceFile::new(path.clone(), canon_path.clone(), content);
        let new_id = self.sources.len();
        self.paths.insert(canon_path, SourceId(new_id));
        self.sources.push(new_source);
        Ok(SourceId(new_id))
    }

    pub fn get_content<'a>(&'a self, id: SourceId) -> Option<&'a str> {
        if id.0 > self.sources.len() {
            return None;
        }
        self.sources.get(id.0).map(|src| src.content())
    }
}

fn get_host_triple() -> &'static str {
    "x86_64-unknown-linux-gnu"
}
