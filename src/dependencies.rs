#[derive(Clone)]
pub struct Span
{
    pub start: Position,
    pub end  : Position
}

#[derive(Clone)]
pub struct Position
{
    pub column: usize,
    pub line  : usize
}
