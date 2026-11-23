use calsc_data_structs::fast_cell::FastCell;

use crate::file::SpannedFile;

pub struct FileMap {
    pub files: FastCell<Vec<SpannedFile>>,
}

impl FileMap {
    pub fn new() -> Self {
        Self {
            files: FastCell::new(vec![]),
        }
    }
}
