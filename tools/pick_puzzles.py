"""Picks the puzzles shipped with the app from the Lichess puzzle database (CC0).

    zstdcat lichess_db_puzzle.csv.zst | python tools/pick_puzzles.py src/games/chess/puzzles.txt

Download the database from https://database.lichess.org/#puzzles. The same database always gives
the same selection.
"""

import csv
import hashlib
import io
import sys
from collections import defaultdict

# Lichess tag -> theme in the app. A puzzle is used only if it has exactly one of them, so that
# it trains what its theme says.
THEMES = {
    "mateIn1": "MateIn1",
    "mateIn2": "MateIn2",
    "hangingPiece": "HangingPiece",
    "fork": "Fork",
    "pin": "Pin",
    "skewer": "Skewer",
    "discoveredAttack": "DiscoveredAttack",
    "capturingDefender": "CapturingDefender",
    "deflection": "Deflection",
    "trappedPiece": "TrappedPiece",
}
# Tags that would make the theme misleading.
AVOID = {"mate", "mateIn3", "mateIn4", "mateIn5", "doubleCheck", "underPromotion", "attraction",
         "interference", "xRayAttack", "zugzwang", "quietMove", "defensiveMove", "sacrifice"}
BANDS = [(500, 800), (800, 1100), (1100, 1400), (1400, 1700), (1700, 2000)]
PER_BAND = 24
MAX_PLIES = 6  # The opponent's first move and up to three moves of the player.


def visibly_wins(fen, moves):
    """Whether the player captures or promotes at some point, so the gain can be seen."""
    board = {}
    for row, text in enumerate(fen.split()[0].split("/")):
        file = 0
        for c in text:
            if c.isdigit():
                file += int(c)
            else:
                board["abcdefgh"[file] + str(8 - row)] = c
                file += 1
    for ply, move in enumerate(moves.split()):
        start, end = move[:2], move[2:4]
        piece = board.pop(start)
        en_passant = piece in "pP" and start[0] != end[0]
        if ply % 2 == 1 and (end in board or en_passant or len(move) > 4):
            return True
        if piece in "kK" and abs(ord(start[0]) - ord(end[0])) == 2:
            rook, side = ("h", "f") if end[0] == "g" else ("a", "d")
            board[side + end[1]] = board.pop(rook + end[1])
        board[end] = piece
    return False


def main(target):
    found = defaultdict(list)
    for row in csv.DictReader(io.TextIOWrapper(sys.stdin.buffer, encoding="utf-8", newline="")):
        if int(row["Popularity"]) < 92 or int(row["NbPlays"]) < 1000:
            continue
        if int(row["RatingDeviation"]) > 85 or row["Moves"].count(" ") >= MAX_PLIES:
            continue
        tags = set(row["Themes"].split())
        themes = tags & THEMES.keys()
        if len(themes) != 1:
            continue
        theme = THEMES[themes.pop()]
        if tags & (AVOID - {"mate", "sacrifice"} if theme.startswith("Mate") else AVOID):
            continue
        if not theme.startswith("Mate") and not visibly_wins(row["FEN"], row["Moves"]):
            continue
        rating = int(row["Rating"])
        band = next((b for b, (lo, hi) in enumerate(BANDS) if lo <= rating < hi), None)
        if band is not None:
            # A hash of the id shuffles puzzles without depending on their order in the file.
            key = hashlib.sha256(row["PuzzleId"].encode()).digest()
            found[theme, band].append((key, rating, row["PuzzleId"], row["FEN"], row["Moves"]))

    with open(target, "w", encoding="utf-8", newline="\n") as out:
        out.write("# Lichess puzzle database, CC0: https://database.lichess.org/#puzzles\n")
        out.write("# Picked by tools/pick_puzzles.py. id;rating;FEN;moves (the opponent moves first)\n")
        for theme in THEMES.values():
            out.write(f"[{theme}]\n")
            picked = []
            for band in range(len(BANDS)):
                candidates = sorted(found[theme, band])
                print(f"{theme:18} {BANDS[band]}: {len(candidates)}")
                picked += [c[1:] for c in candidates[:PER_BAND]]
            for rating, puzzle, fen, moves in sorted(picked):
                out.write(f"{puzzle};{rating};{fen};{moves}\n")


main(*sys.argv[1:])
