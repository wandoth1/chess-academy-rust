# Chess Academy Rust

An interactive native desktop **Chess & East Asian Board Games Academy** built in pure **Rust** (`eframe` / `egui`). Designed specifically to **teach**, not just play: learn piece movements, classic openings, endgame checkmates, and tactical patterns with a live AI Coach, plus Checkers, Chinese Checkers, Go (Igo / Weiqi 9×9), and Gomoku (15×15).

## Highlights

- **5 Board Games in One Native App**
  - **Chess** (full FIDE rules: castling, en passant, promotion, stalemate, insufficient material, SAN notation; to keep it simple, threefold repetition and the 50-move rule end the game without having to claim the draw)
  - **Checkers (8×8)** (mandatory captures, multi-jump chains, king promotion)
  - **Chinese Checkers** (authentic 121-hole 6-pointed star, BFS multi-hop chain jumps)
  - **Go 9×9 (Igo / Weiqi)** (liberties, group captures, suicide prevention, Ko rule, Chinese area scoring with 5.5 komi, Atari alerts)
  - **Gomoku 15×15** (5-in-a-row detection, threat scanner for Open-3 / Open-4 / Double-3 forks)
- **Interactive Academy Mode (36 Guided Lessons)** — progress is saved between sessions, and the test suite checks that what each lesson *says* is true, not just that its moves are legal
  - **Chess — 22 lessons across 4 tracks:**
    - *Movements* (6): Pawn & En Passant, Knight L-Jump, Bishop Diagonals, Rook Open File, Queen Coordination, Castling
    - *Openings* (6): Italian Game, Ruy Lopez, Sicilian Defense, Queen's Gambit, London System, French Defense
    - *Endgames* (5): Back-Rank Mate, Two-Rook Ladder Mate, King & Queen Mating Net, Pawn Promotion, King Opposition
    - *Tactics* (5): Royal Knight Fork, Absolute Pin, Skewer, Scholar's Mate in 1, Discovered Attack
  - **Checkers** (4 lessons): Diagonal Movement, Mandatory Capture, Double-Jump Combo, Crowning a King
  - **Chinese Checkers** (3 lessons): Single Hop, Triple Chain-Jump Combo, Stepping Bridge
  - **Go 9×9** (4 lessons): Capture from Atari, Capturing a Group, Escaping Atari, Living with Two Eyes
  - **Gomoku 15×15** (3 lessons): Open Three, Block Winning Four, Double-Three Fork
- **Chess exercises (1,140 Lichess puzzles)** — in the Academy, offline
  - 10 themes: mate in 1 and 2, undefended pieces, double attacks, pins, skewers, discovered attacks, capturing the defender, deflection, and trapped pieces
  - Follows your level, and brings back the ones you miss after 10 minutes, then 1, 3 and 7 days
  - Explains why a wrong move fails without giving the answer away, and gives hints step by step
- **Live AI Coach**
  - Move quality classification (*Book*, *Best*, *Good*, *Inaccuracy*, *Mistake*, *Blunder*)
  - Names the concrete reason for each mistake: the piece you lose and who takes it, the mate you allow or miss, and forks, pins, skewers and discovered attacks on either side
  - Only claims a tactic when no answer saves the material; otherwise it falls back to general principles
  - Opening book recognizer (12 classic openings with strategic ideas)
  - Hanging-piece warning rings, safe-vs-attacked legal move dots, vertical evaluation bar, and vector hint arrows
  - Slow AI moves, hints and the coach run in the background (4 difficulty levels: *Novice*, *Club*, *Tactical*, *Master*)
  - Move notation in the UI language (*Nf3* / *Cf3*)
- **Multi-Language UI (4 Languages, Live Switching)**
  - English (`EN`), Spanish (`ES`), Japanese (`JA`), and Chinese (`ZH`)
  - Automatic system CJK fallback font loading for crisp Japanese and Chinese rendering
- **3 Curated Themes & 3D Rendering**
  - *Walnut*, *Midnight*, and *Sakura Zen* themes
  - Raymarched 3D Staunton pieces and stones, baked into sprites at startup, on a perspective board; a flat 2D view is one click away

## Architecture

```text
src/
├── main.rs                    # Window setup, CJK font loader
├── icon.rs                    # App icon, drawn in code
├── i18n.rs                    # Multi-language localization (EN / ES / JA / ZH)
├── util.rs                    # Lightweight RNG utilities
├── tests.rs                   # Unit tests (perft, rules, AI, coach)
├── lesson_tests.rs            # Checks that every lesson teaches something true
├── coach_tests.rs             # Checks that what the coach says is true
├── games/
│   ├── mod.rs                 # Shared GameKind, AppMode, Difficulty enums
│   ├── chess/
│   │   ├── board.rs           # Full FIDE rules, FEN, SAN, perft
│   │   ├── ai.rs              # Negamax alpha-beta + PST + quiescence search
│   │   ├── coach.rs           # Opening recognizer, move grader, hanging pieces
│   │   ├── puzzles.rs         # Lichess puzzles, player level and spaced repetition
│   │   ├── puzzles.txt        # The puzzles, picked by tools/pick_puzzles.py
│   │   ├── tactics.rs         # Finds the fork, pin, skewer... behind a move
│   │   ├── reasons.rs         # Puts the coach's reasons into words (EN / ES / JA / ZH)
│   │   └── academy.rs         # 22 interactive Chess lessons (4 tracks)
│   ├── checkers/mod.rs        # 8×8 Checkers engine, AI & 4 lessons
│   ├── chinese_checkers/mod.rs# 121-hole star engine, BFS chain jumps & 3 lessons
│   ├── go/mod.rs              # 9×9 Go engine, Atari/Ko/scoring & 4 lessons
│   ├── go/playout.rs          # Monte Carlo playouts for the stronger Go levels
│   └── gomoku/mod.rs          # 15×15 Gomoku engine, threat AI & 3 lessons
└── ui/
    ├── mod.rs                 # Main eframe app, top bar, coaching/academy panels
    ├── job.rs                 # Runs slow AI work on a background thread
    ├── persistence.rs         # Saves lesson and exercise progress, and preferences
    ├── fit.rs                 # Fits texts, controls and piece detail to the window
    ├── puzzles.rs             # Exercises tab of the Academy
    ├── theme.rs               # Walnut, Midnight, Sakura Zen palettes
    ├── sprites_3d.rs          # Raymarches the 3D pieces and stones into sprites
    ├── chess_renderer.rs      # Chess board in 3D or 2D, eval bar, guide arrows
    └── board_renderers.rs     # Checkers, Chinese Checkers, Go, Gomoku renderers
```

## Build, Run & Test

Requires **Rust** (stable toolchain, edition 2021).

```bash
# Run the full test suite (includes chess perft(1..3) and all 36 academy lessons and 1,140 exercises)
cargo test

# Run in release mode
cargo run --release

# Build standalone release binary
cargo build --release
```

### Releases

GitHub Actions tests every change and builds `ChessAcademy.exe`. Pushing a tag such as `v0.4.0` prepares a draft release with that file, its SHA-256 and a record of the code it was built from, which anyone can check with:

```bash
gh attestation verify ChessAcademy.exe --repo wandoth1/chess-academy-rust
```

## License

This project is licensed under the [MIT License](LICENSE). The puzzles come from the [Lichess puzzle database](https://database.lichess.org/#puzzles), released under CC0.
