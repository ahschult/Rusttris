# RustTris 

A classic Tetris clone built with **Rust** and the **Macroquad** game engine. This project features smooth gameplay, a progressive leveling system, and clean, modular code.

---

## Features

* **Classic Mechanics:** Full implementation of the 7 standard Tetromino types (I, O, T, S, Z, J, L) with accurate colors.
* **Progressive Difficulty:** Fall speed increases as you clear lines and level up.
* **Scoring System:** Based on the classic Nintendo scoring formula ($Score = LineScore \times (Level + 1)$).
* **Piece Preview:** See the next piece coming up to plan your strategy.
* **Hard Drop:** Instantly drop pieces for faster play.
* **Pause & Restart:** Easily pause the action or restart after a game over.

---

## Controls

| Action | Keys |
| :--- | :--- |
| **Move Left** | `A` or `Left Arrow` |
| **Move Right** | `D` or `Right Arrow` |
| **Rotate** | `W` or `Up Arrow` |
| **Soft Drop** | `S` or `Down Arrow` |
| **Hard Drop** | `Enter` |
| **Pause** | `P` or `Space` |
| **Restart** | `R` (only on Game Over) |

---

## Getting Started

### Prerequisites

You will need the Rust toolchain installed. If you don't have it, get it at [rustup.rs](https://rustup.rs/).

### Installation & Running

1.  **Clone the repository:**
    ```bash
    git clone [https://github.com/yourusername/rust-tris.git](https://github.com/yourusername/rust-tris.git)
    cd rust-tris
    ```

2.  **Add Dependencies:**
    Ensure your `Cargo.toml` includes the following:
    ```toml
    [dependencies]
    macroquad = "0.4"
    ```

3.  **Run the game:**
    ```bash
    cargo run --release
    ```

---

## Technical Overview

The game logic is structured into several key components:

* **Tetromino Logic:** Handles the shapes, colors, and the matrix-based rotation algorithm.
* **Collision Detection:** A robust `can_place` check that validates moves against board boundaries and existing locked cells.
* **Line Clearing:** Scans the board for full rows, clears them, and shifts the remaining blocks down using a recursive-style shift.
* **Game Loop:** Utilizes `macroquad::main` to manage the `handle_input`, `update`, and `draw` cycle at 60+ FPS.



---

## Project Structure

* `Cell`: Represents a single block on the grid.
* `Tetromino`: Defines the geometry and rotation of shapes.
* `Piece`: Tracks the active piece currently falling.
* `Game`: The main state machine managing the board, score, and game status.

---

## 📜 License

This project is open-source. Feel free to use, modify, and distribute it for educational or personal use.
