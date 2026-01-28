use macroquad::prelude::*;
use std::collections::HashMap;

const BOARD_WIDTH: usize = 10;
const BOARD_HEIGHT: usize = 20;
const CELL_SIZE: f32 = 30.0;
const BOARD_X: f32 = 50.0;
const BOARD_Y: f32 = 50.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum TetrominoType {
    I, O, T, S, Z, J, L
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Cell {
    filled: bool,
    color: Color,
}

impl Default for Cell {
    fn default() -> Self {
        Cell { filled: false, color: BLACK }
    }
}

#[derive(Clone)]
struct Tetromino {
    shape: Vec<Vec<bool>>,
    color: Color,
    tetromino_type: TetrominoType,
}

struct Piece {
    tetromino: Tetromino,
    x: i32,
    y: i32,
}

struct Game {
    board: [[Cell; BOARD_WIDTH]; BOARD_HEIGHT],
    current_piece: Option<Piece>,
    next_piece: Tetromino,
    score: u32,
    level: u32,
    lines_cleared: u32,
    fall_timer: f32,
    fall_speed: f32,
    game_over: bool,
    paused: bool,
}

impl Tetromino {
    fn new(tetromino_type: TetrominoType) -> Self {
        let (shape, color) = match tetromino_type {
            TetrominoType::I => (vec![
                vec![false, false, false, false],
                vec![true, true, true, true],
                vec![false, false, false, false],
                vec![false, false, false, false],
            ], SKYBLUE),
            TetrominoType::O => (vec![
                vec![true, true],
                vec![true, true],
            ], YELLOW),
            TetrominoType::T => (vec![
                vec![false, true, false],
                vec![true, true, true],
                vec![false, false, false],
            ], PURPLE),
            TetrominoType::S => (vec![
                vec![false, true, true],
                vec![true, true, false],
                vec![false, false, false],
            ], GREEN),
            TetrominoType::Z => (vec![
                vec![true, true, false],
                vec![false, true, true],
                vec![false, false, false],
            ], RED),
            TetrominoType::J => (vec![
                vec![true, false, false],
                vec![true, true, true],
                vec![false, false, false],
            ], BLUE),
            TetrominoType::L => (vec![
                vec![false, false, true],
                vec![true, true, true],
                vec![false, false, false],
            ], ORANGE),
        };
        
        Tetromino { shape, color, tetromino_type }
    }

    fn rotate(&self) -> Tetromino {
        let size = self.shape.len();
        let mut rotated = vec![vec![false; size]; size];
        
        for i in 0..size {
            for j in 0..size {
                rotated[j][size - 1 - i] = self.shape[i][j];
            }
        }
        
        Tetromino {
            shape: rotated,
            color: self.color,
            tetromino_type: self.tetromino_type,
        }
    }
}

impl Game {
    fn new() -> Self {
        let mut game = Game {
            board: [[Cell::default(); BOARD_WIDTH]; BOARD_HEIGHT],
            current_piece: None,
            next_piece: Self::random_tetromino(),
            score: 0,
            level: 1,
            lines_cleared: 0,
            fall_timer: 0.0,
            fall_speed: 1.0,
            game_over: false,
            paused: false,
        };
        game.spawn_piece();
        game
    }

    fn random_tetromino() -> Tetromino {
        let types = [
            TetrominoType::I, TetrominoType::O, TetrominoType::T,
            TetrominoType::S, TetrominoType::Z, TetrominoType::J, TetrominoType::L
        ];
        let index = rand::gen_range(0, types.len());
        Tetromino::new(types[index])
    }

    fn spawn_piece(&mut self) {
        let tetromino = self.next_piece.clone();
        self.next_piece = Self::random_tetromino();
        
        let start_x = (BOARD_WIDTH as i32 - tetromino.shape[0].len() as i32) / 2;
        let start_y = 0;

        if self.can_place(&tetromino, start_x, start_y) {
            self.current_piece = Some(Piece {
                tetromino,
                x: start_x,
                y: start_y,
            });
        } else {
            self.game_over = true;
        }
    }

    fn can_place(&self, tetromino: &Tetromino, x: i32, y: i32) -> bool {
        for (dy, row) in tetromino.shape.iter().enumerate() {
            for (dx, &cell) in row.iter().enumerate() {
                if cell {
                    let nx = x + dx as i32;
                    let ny = y + dy as i32;
                    
                    if nx < 0 || nx >= BOARD_WIDTH as i32 || 
                       ny >= BOARD_HEIGHT as i32 || 
                       (ny >= 0 && self.board[ny as usize][nx as usize].filled) {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn place_piece(&mut self) {
        if let Some(ref piece) = self.current_piece {
            for (dy, row) in piece.tetromino.shape.iter().enumerate() {
                for (dx, &cell) in row.iter().enumerate() {
                    if cell {
                        let x = piece.x + dx as i32;
                        let y = piece.y + dy as i32;
                        if y >= 0 && y < BOARD_HEIGHT as i32 && x >= 0 && x < BOARD_WIDTH as i32 {
                            self.board[y as usize][x as usize] = Cell {
                                filled: true,
                                color: piece.tetromino.color,
                            };
                        }
                    }
                }
            }
        }
        self.current_piece = None;
        self.clear_lines();
        self.spawn_piece();
    }

    fn clear_lines(&mut self) {
        let mut lines_to_clear = Vec::new();
        
        for y in 0..BOARD_HEIGHT {
            if self.board[y].iter().all(|cell| cell.filled) {
                lines_to_clear.push(y);
            }
        }

        for &line in &lines_to_clear {
            for y in (1..=line).rev() {
                self.board[y] = self.board[y - 1];
            }
            self.board[0] = [Cell::default(); BOARD_WIDTH];
        }

        let lines_cleared = lines_to_clear.len() as u32;
        self.lines_cleared += lines_cleared;
        
        // Scoring system
        let line_scores = [0, 40, 100, 300, 1200];
        if lines_cleared > 0 && lines_cleared <= 4 {
            self.score += line_scores[lines_cleared as usize] * (self.level + 1);
        }

        self.level = (self.lines_cleared / 10) + 1;
        self.fall_speed = 1.0 - (self.level as f32 * 0.1).min(0.9);
    }

    fn move_piece(&mut self, dx: i32, dy: i32) -> bool {
        if let Some(ref piece) = self.current_piece {
            let new_x = piece.x + dx;
            let new_y = piece.y + dy;
            
            if self.can_place(&piece.tetromino, new_x, new_y) {
                if let Some(ref mut piece) = self.current_piece {
                    piece.x = new_x;
                    piece.y = new_y;
                }
                return true;
            }
        }
        false
    }

    fn rotate_piece(&mut self) {
        if let Some(ref piece) = self.current_piece {
            let rotated = piece.tetromino.rotate();
            if self.can_place(&rotated, piece.x, piece.y) {
                if let Some(ref mut piece) = self.current_piece {
                    piece.tetromino = rotated;
                }
            }
        }
    }

    fn hard_drop(&mut self) {
        while self.move_piece(0, 1) {}
        self.place_piece();
    }

    fn update(&mut self, dt: f32) {
        if self.game_over || self.paused {
            return;
        }

        self.fall_timer += dt;
        if self.fall_timer >= self.fall_speed {
            self.fall_timer = 0.0;
            if !self.move_piece(0, 1) {
                self.place_piece();
            }
        }
    }

    fn handle_input(&mut self) {
        if self.game_over {
            if is_key_pressed(KeyCode::R) {
                *self = Game::new();
            }
            return;
        }

        if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Space) {
            self.paused = !self.paused;
        }

        if self.paused {
            return;
        }

        if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            self.move_piece(-1, 0);
        }
        if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            self.move_piece(1, 0);
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            self.move_piece(0, 1);
        }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            self.rotate_piece();
        }
        if is_key_pressed(KeyCode::Enter) {
            self.hard_drop();
        }
    }

    fn draw(&self) {
        clear_background(BLACK);

        draw_rectangle(
            BOARD_X - 2.0,
            BOARD_Y - 2.0,
            BOARD_WIDTH as f32 * CELL_SIZE + 4.0,
            BOARD_HEIGHT as f32 * CELL_SIZE + 4.0,
            WHITE,
        );

        for y in 0..BOARD_HEIGHT {
            for x in 0..BOARD_WIDTH {
                let cell = &self.board[y][x];
                let color = if cell.filled { cell.color } else { GRAY };
                
                draw_rectangle(
                    BOARD_X + x as f32 * CELL_SIZE,
                    BOARD_Y + y as f32 * CELL_SIZE,
                    CELL_SIZE - 1.0,
                    CELL_SIZE - 1.0,
                    color,
                );
            }
        }

        if let Some(ref piece) = self.current_piece {
            for (dy, row) in piece.tetromino.shape.iter().enumerate() {
                for (dx, &cell) in row.iter().enumerate() {
                    if cell {
                        let x = piece.x + dx as i32;
                        let y = piece.y + dy as i32;
                        
                        if x >= 0 && x < BOARD_WIDTH as i32 && y >= 0 {
                            draw_rectangle(
                                BOARD_X + x as f32 * CELL_SIZE,
                                BOARD_Y + y as f32 * CELL_SIZE,
                                CELL_SIZE - 1.0,
                                CELL_SIZE - 1.0,
                                piece.tetromino.color,
                            );
                        }
                    }
                }
            }
        }

        let preview_x = BOARD_X + (BOARD_WIDTH as f32 + 2.0) * CELL_SIZE;
        let preview_y = BOARD_Y;
        
        draw_text("NEXT:", preview_x, preview_y - 10.0, 20.0, WHITE);
        
        for (dy, row) in self.next_piece.shape.iter().enumerate() {
            for (dx, &cell) in row.iter().enumerate() {
                if cell {
                    draw_rectangle(
                        preview_x + dx as f32 * CELL_SIZE * 0.7,
                        preview_y + dy as f32 * CELL_SIZE * 0.7,
                        CELL_SIZE * 0.7 - 1.0,
                        CELL_SIZE * 0.7 - 1.0,
                        self.next_piece.color,
                    );
                }
            }
        }

        let ui_x = preview_x;
        let ui_y = preview_y + 150.0;
        
        draw_text(&format!("Score: {}", self.score), ui_x, ui_y, 20.0, WHITE);
        draw_text(&format!("Level: {}", self.level), ui_x, ui_y + 25.0, 20.0, WHITE);
        draw_text(&format!("Lines: {}", self.lines_cleared), ui_x, ui_y + 50.0, 20.0, WHITE);

        let controls_y = ui_y + 100.0;
        draw_text("Controls:", ui_x, controls_y, 18.0, LIGHTGRAY);
        draw_text("A/D or ←/→: Move", ui_x, controls_y + 20.0, 14.0, LIGHTGRAY);
        draw_text("W or ↑: Rotate", ui_x, controls_y + 35.0, 14.0, LIGHTGRAY);
        draw_text("S or ↓: Soft drop", ui_x, controls_y + 50.0, 14.0, LIGHTGRAY);
        draw_text("Enter: Hard drop", ui_x, controls_y + 65.0, 14.0, LIGHTGRAY);
        draw_text("P/Space: Pause", ui_x, controls_y + 80.0, 14.0, LIGHTGRAY);

        if self.paused {
            let text = "PAUSED";
            let text_size = measure_text(text, None, 40, 1.0);
            draw_text(
                text,
                screen_width() / 2.0 - text_size.width / 2.0,
                screen_height() / 2.0,
                40.0,
                YELLOW,
            );
        }

        if self.game_over {
            let text1 = "GAME OVER";
            let text2 = "Press R to restart";
            let text1_size = measure_text(text1, None, 40, 1.0);
            let text2_size = measure_text(text2, None, 20, 1.0);
            
            draw_text(
                text1,
                screen_width() / 2.0 - text1_size.width / 2.0,
                screen_height() / 2.0 - 20.0,
                40.0,
                RED,
            );
            draw_text(
                text2,
                screen_width() / 2.0 - text2_size.width / 2.0,
                screen_height() / 2.0 + 20.0,
                20.0,
                WHITE,
            );
        }

        draw_text("RUSTTRIS", 20.0, 30.0, 24.0, WHITE);
    }
}

#[macroquad::main("RustTris")]
async fn main() {
    let mut game = Game::new();
    
    loop {
        let dt = get_frame_time();
        
        game.handle_input();
        game.update(dt);
        game.draw();
        
        next_frame().await;
    }
}

