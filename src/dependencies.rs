#[derive(Clone)]
#[derive(Debug)]
pub struct Span
{
    pub start: Position,
    pub end  : Position
}

#[derive(Clone)]
#[derive(Debug)]
pub struct Position
{
    pub column: usize,
    pub line  : usize
}
