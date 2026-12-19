#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Command {
    pub args: Vec<String>,
    pub redirect_in: Option<String>,
    pub redirect_out: Option<Redirection>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Redirection {
    pub kind: RedirectKind,
    pub target: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RedirectKind {
    Out,
    Append,
}

pub type Pipeline = Vec<Command>;
pub type Program = Vec<Pipeline>;
