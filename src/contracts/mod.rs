pub enum OsCont {
    Iorules,
}

pub trait Contract: Send {
    fn name(&self) -> &str;
}

pub struct Iorules {}

impl Contract for Iorules {
    fn name(&self) -> &str {
        todo!()
    }
}
