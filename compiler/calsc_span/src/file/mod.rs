use std::path::PathBuf;

use crate::BytePos;

pub struct SpannedFile {
    pub name: PathBuf,

    pub contents: String,

    pub lines: Vec<SpannedLine>,
}

pub struct SpannedLine {
    pub start_ind: BytePos,
    pub len: usize,
}

pub enum LinePopulationError {
    LineTooBig(usize),
    FileTooBig,
}

impl SpannedFile {
    pub fn new(name: PathBuf, contents: String) -> Self {
        Self {
            name,
            contents,
            lines: vec![],
        }
    }

    pub fn populate_lines(&mut self) -> Result<(), LinePopulationError> {
        let mut current_ind = 0;
        let mut line_ind = 0;

        for line in self.contents.lines() {
            let start_pos = BytePos(current_ind);

            self.lines.push(SpannedLine::new(start_pos, line.len()));

            if line.len() > u32::MAX as usize {
                return Err(LinePopulationError::LineTooBig(line_ind));
            }

            if let Some(res) = current_ind.checked_add(line.len() as u32) {
                current_ind = res;
            } else {
                return Err(LinePopulationError::FileTooBig);
            }

            line_ind += 1;
        }

        self.contents.lines().for_each(|f| {
            let start_pos = BytePos(current_ind);

            self.lines.push(SpannedLine::new(start_pos, f.len()));

            if f.len() > u32::MAX as usize {
                return;
            }

            current_ind += f.len() as u32;
        });

        Ok(())
    }
}

impl SpannedLine {
    pub const fn new(start_ind: BytePos, len: usize) -> Self {
        SpannedLine { start_ind, len }
    }
}
