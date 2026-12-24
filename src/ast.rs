#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    String(String),
    Number(f64),
    Boolean(bool),
    Identifier(String),
    List(Vec<Expr>),
    Index {
        collection: Box<Expr>,
        index: Box<Expr>,
    },
    Call {
        name: String,
        arguments: Vec<Expr>,
    },
    Binary {
        left: Box<Expr>,
        operator: BinaryOperator,
        right: Box<Expr>,
    },
    KeyPressed(Box<Expr>),
    Random(Box<Expr>),
    Touches { left: String, right: String },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Power,
    Equal,
    NotEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Start,
    Update,
    KeyPressed(Expr),
    Touches { left: String, right: String },
    Clicked,
    Timer(Expr),
    Custom(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Show(Expr),
    Set {
        name: String,
        value: Expr,
    },
    Ask(Expr),
    Calculate(Expr),
    Solve { variable: String, a: f64, b: f64, c: f64, d: f64 },
    Graph { x: Expr, y: Expr },
    Repeat {
        count: Expr,
        body: Vec<Statement>,
    },
    If {
        condition: Expr,
        then_branch: Vec<Statement>,
        else_branch: Vec<Statement>,
    },
    Function {
        name: String,
        parameters: Vec<String>,
        body: Vec<Statement>,
    },
    Call {
        name: String,
        arguments: Vec<Expr>,
    },
    For {
        variable: String,
        collection: Expr,
        body: Vec<Statement>,
    },
    Game {
        name: Expr,
        body: Vec<Statement>,
    },
    Player(String),
    Object(String),
    Position {
        name: String,
        x: Expr,
        y: Expr,
    },
    Move {
        name: String,
        x: Expr,
        y: Expr,
    },
    Velocity { name: String, x: Expr, y: Expr },
    Boundary { name: String, min_x: Expr, max_x: Expr, min_y: Expr, max_y: Expr },
    Score(Expr),
    Lives(Expr),
    GameOver,
    Restart,
    ClearScreen,
    Wait(Expr),
    DrawCircle {
        radius: Expr,
        x: Expr,
        y: Expr,
    },
    DrawRectangle {
        width: Expr,
        height: Expr,
        x: Expr,
        y: Expr,
    },
    Sprite { name: String, path: Expr },
    Background { path: Expr },
    Sound { path: Expr },
    Music { path: Expr },
    StopMusic,
    Scene { name: String, body: Vec<Statement> },
    When { event: Event, body: Vec<Statement> },
    Emit(Expr),
    Quiz { name: Expr, body: Vec<Statement> },
    Question(Expr),
    Options(Vec<Expr>),
    QuizAnswer(Expr),
    QuizScore(Expr),
    QuizTimer(Expr),
    QuizRandomize,
    Flashcard { front: Expr, back: Expr },
    Lesson { name: Expr, body: Vec<Statement> },
    Bot { name: Expr, body: Vec<Statement> },
    UserSays { phrase: Expr, body: Vec<Statement> },
    Reply(Expr),
    Remember { name: String, value: Expr },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub statements: Vec<Statement>,
    /// Source line for every parsed statement, in parser traversal order.
    pub statement_lines: Vec<usize>,
}
