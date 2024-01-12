# Numwsweeper

<img src="./doc/icon.png" alt="A pixel-art icon of bomb" width="220" align="right">

Play Minesweeper on your NumWorks calculator!

## How to play

For instructions on how to play minesweeper, see [here](https://minesweepergame.com/strategy/how-to-play-minesweeper.php).

To open a mine, press <kbd>OK</kbd>.

To flag a mine, press <kbd>⮌</kbd> (<kbd>BACK</kbd>).

All mines must be flagged to win.

## Building

Before building, make sure you have [ImageMagick](https://imagemagick.org/index.php) installed. It is necessary for converting the sprites to the correct format.

Once ImageMagick is installed, clone the directory.

```bash
git clone https://codeberg.org/c0smic/numsweeper
cd numsweeper
```

Connect your calculator to your PC and then run `cargo`.

```bash
cargo run
```

Enjoy the game.

### Troubleshooting
<details>
<summary>Show/Hide</summary>
Sometimes, the calculator will crash when opening the app for the first time.

Let the calculator reboot and re-flash the app. It should now work.
</details>


## License
All original code is licensed under the [MIT License](https://codeberg.org/c0smic/numsweeper/src/branch/master/LICENSE).

The original contributions to [`epsilon-sample-app-rust`](https://github.com/numworks/epsilon-sample-app-rust) are licensed under the [BSD-3-Clause license](https://github.com/numworks/epsilon-sample-app-rust/blob/).

## Credits
- [`numworks_utils`](https://github.com/Tatone26/Numworks-python-games/tree/main/apps/numworks_utils) by [Tatone26](https://github.com/Tatone26). Licensed under [The Unlicense](https://github.com/Tatone26/Numworks-python-games/blob/main/LICENSE).

## Disclaimer

We are not affiliated, associated, authorized, endorsed by, or in any way officially connected with NumWorks, or any of its subsidiaries or its affiliates. The official NumWorks website can be found at https://www.numworks.com/.

The names NumWorks as well as related names, marks, emblems and images are registered trademarks of their respective owners.