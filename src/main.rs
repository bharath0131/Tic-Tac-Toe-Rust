use std::{cmp::max, cmp::min, io::{ self }};
use rand::Rng;
use std::process::Command; 

fn clear_terminal() { 
    if cfg!(target_os = "windows") { 
        Command::new("cmd").args(["/C", "cls"]).status().unwrap(); 
    } else { 
        Command::new("clear").status().unwrap(); 
    }
}

fn input_x_or_o() -> char {
    loop {
        println!("Choose between x and o");

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().chars().next() {
            Some('X') | Some('x') => return 'X', 
            Some('O') | Some('o') => return 'O',
            _ => println!("Invalid move!")
        }
    }
}

struct Board {
    cells: [[char; 3]; 3],
}
impl Board {
    fn new() -> Self {
        Self {
            cells: [[' '; 3]; 3],
        }
    }
    fn display(&self) {
        for (i, row) in self.cells.iter().enumerate() {
            println!(" {} | {} | {} ", row[0], row[1], row[2]);

            if i < 2 {
                println!("-----------");
            }
        }
        println!();
    }
}

fn position_to_coords(pos: usize) -> (usize, usize) {
    let row = (pos - 1) / 3;
    let col = (pos - 1) % 3;
    return (row, col);
}

fn player_move(board: &Board) -> usize{
    loop {
        println!("Enter a position (1 to 9)");

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let pos: usize = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a number.");
                continue;
            }
        };

        if pos < 1 || pos > 9 {
            println!("Invalid move, try again in range (1 to 9)");
            continue;
        }
        
        let (row, col) = position_to_coords(pos);

        if board.cells[row][col] != ' ' {
            println!("Chosen position is already occupied, try again.");
            continue;
        }
        
        return pos;
    }
}

fn beginner_bot(board: &Board) -> usize {
    loop {
        let mut rng = rand::thread_rng();
        let bot_move = rng.gen_range(1..10);    

        let (row, col) = position_to_coords(bot_move);

        if board.cells[row][col] != ' ' {
            continue;
        }

        return bot_move;
    }
}

fn find_winning_move(board: &mut Board, bot_pick: char) -> usize {
    for pos in 1..10 {
        let (row, col) = position_to_coords(pos);
        if board.cells[row][col] == ' ' {
            board.cells[row][col] = bot_pick;
            if check_win(board) == bot_pick {
                board.cells[row][col] = ' ';
                return pos;
            }
            board.cells[row][col] = ' ';
        }
    }
    return 0;
}

fn medium_bot(board: &mut Board, bot_pick: char, player_pick: char) -> usize {
    // Check if bot can have a chance of winning
    let pos= find_winning_move(board, bot_pick);
    if pos != 0 {
        return pos;
    }
    
    // Check if player has chance of winning if yes, block it with the bot move
    let pos = find_winning_move(board, player_pick);
    if pos != 0 {
        return pos;
    }

    // If no one has chance of winning, i.e no winning move for bot and no blocking move for bot
    beginner_bot(board)
}

fn hard_bot(board: &mut Board, bot_pick: char, player_pick: char) -> usize {
    let mut best_score = i32::MIN;
    let mut best_move = 0;

    for pos in 1..=9 {
        let (row, col) = position_to_coords(pos);

        if board.cells[row][col] == ' ' {
            board.cells[row][col] = bot_pick;

            let score = minimax(board, false, player_pick, bot_pick, 1);

            board.cells[row][col] = ' ';

            if score > best_score {
                best_score = score;
                best_move = pos;
            }
        }
    }

    best_move
}

fn minimax(
    board: &mut Board,
    is_bot_turn: bool,
    player_pick: char,
    bot_pick: char,
    depth: i32,
) -> i32 {
    let winner = check_win(board);

    if winner == bot_pick {
        return 10 - depth;
    }

    if winner == player_pick {
        return depth - 10;
    }

    if check_draw(board) {
        return 0;
    }

    if is_bot_turn {
        let mut best_score = i32::MIN;

        for pos in 1..=9 {
            let (row, col) = position_to_coords(pos);

            if board.cells[row][col] == ' ' {
                board.cells[row][col] = bot_pick;

                let score = minimax(
                    board,
                    false,
                    player_pick,
                    bot_pick,
                    depth + 1,
                );

                board.cells[row][col] = ' ';

                best_score = max(best_score, score);
            }
        }

        best_score
    } else {
        let mut best_score = i32::MAX;

        for pos in 1..=9 {
            let (row, col) = position_to_coords(pos);

            if board.cells[row][col] == ' ' {
                board.cells[row][col] = player_pick;

                let score = minimax(
                    board,
                    true,
                    player_pick,
                    bot_pick,
                    depth + 1,
                );

                board.cells[row][col] = ' ';

                best_score = min(best_score, score);
            }
        }

        best_score
    }
}

fn check_win(board: &Board) -> char {
    
    // Rows
    for r in 0..3 {
        if board.cells[r][0] != ' '
            && board.cells[r][0] == board.cells[r][1]
            && board.cells[r][1] == board.cells[r][2]
        {
            return board.cells[r][0];
        }
    }

    // Columns
    for c in 0..3 {
        if board.cells[0][c] != ' '
            && board.cells[0][c] == board.cells[1][c]
            && board.cells[1][c] == board.cells[2][c]
        {
            return board.cells[0][c];
        }
    }

    // Main diagonal
    if board.cells[0][0] != ' '
        && board.cells[0][0] == board.cells[1][1]
        && board.cells[1][1] == board.cells[2][2]
    {
        return board.cells[0][0];
    }

    // Anti-diagonal
    if board.cells[0][2] != ' '
        && board.cells[0][2] == board.cells[1][1]
        && board.cells[1][1] == board.cells[2][0]
    {
        return board.cells[0][2];
    }

    ' '
}

fn check_draw(board: &Board) -> bool {
    check_full(board) && check_win(board) == ' '
}

fn check_full(board: &Board) -> bool {
    for r in 0..3 {
        for c in 0..3 {
            if board.cells[r][c] == ' ' {
                return false;
            }
        }
    }
    true
}

fn make_move(board: &mut Board, pos: usize, symbol: char) {
    let (row, col) = position_to_coords(pos);

    board.cells[row][col] = symbol;

    board.display();
}

fn game_over(board: &Board, player_pick: char) -> bool {
    let winner = check_win(board);

    if winner != ' ' {
        if winner == player_pick {
            println!("You have won the match!");
        } else {
            println!("You lost the match!");
        }

        return true;
    }

    if check_draw(board) {
        println!("Draw match");
        return true;
    }

    false
}

fn start_game( player_pick: char, board: &mut Board, difficulty: Difficulty ) {
    let bot_pick = if player_pick == 'X' {
        'O'
    } else {
        'X'
    };

    loop {
        let player_pos = player_move(board);

        make_move(board, player_pos, player_pick);

        if game_over(board, player_pick) {
            break;
        }

        let bot_pos = match difficulty {
            Difficulty::Beginner => beginner_bot(board),
            Difficulty::Medium => medium_bot(board, bot_pick, player_pick),
            Difficulty::Hard => hard_bot(board, bot_pick, player_pick),
        };

        make_move(board, bot_pos, bot_pick);

        if game_over(board, player_pick) {
            break;
        }
    }
}

fn play_again() -> bool {
    loop {
        println!("Up for another match? (y/n)");

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().to_lowercase().as_str() {
            "y" | "yes" => return true,
            "n" | "no" => return false,
            _ => println!("Please enter y or n."),
        }
    }
}

enum Difficulty {
    Beginner,
    Medium,
    Hard,
}

fn choose_difficulty() -> Difficulty {
    loop {
        println!("Choose bot difficulty:");
        println!("1. Beginner");
        println!("2. Medium");
        println!("3. Hard");

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim() {
            "1" => return Difficulty::Beginner,
            "2" => return Difficulty::Medium,
            "3" => return Difficulty::Hard,
            _ => println!("Invalid choice!"),
        }
    }
}

fn main() {
    loop {
        clear_terminal();

        let player_pick = input_x_or_o();
        let difficulty = choose_difficulty();

        let mut board = Board::new();

        board.display();

        start_game(player_pick, &mut board, difficulty);
        
        if !play_again() {
            println!("GG!");
            break;
        }
    }
}

