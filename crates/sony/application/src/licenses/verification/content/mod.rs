use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Content {
    identifier: String,
    block_length: usize,
    length: usize,
}

impl Layer for Content {
    type Layer = ApplicationLayer;
}

impl Content {
    pub fn identifier(&self) -> &str {
        &self.identifier
    }

    pub fn block_length(&self) -> usize {
        self.block_length
    }

    pub fn length(&self) -> usize {
        self.length
    }
}

impl From<(String, usize, usize)> for Content {
    fn from((identifier, block_length, length): (String, usize, usize)) -> Self {
        Self {
            identifier,
            block_length,
            length,
        }
    }
}
