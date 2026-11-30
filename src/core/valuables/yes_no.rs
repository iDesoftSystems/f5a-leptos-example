use std::fmt::Display;

pub struct YesNo(pub bool);

impl YesNo {
    pub fn name(&self) -> &'static str {
        match self.0 {
            true => "Yes",
            false => "No",
        }
    }
}

impl Display for YesNo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}
