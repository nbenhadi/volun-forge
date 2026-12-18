# 0002: Read the maze from the WASM memory

## Problem

The game draws the maze with PixiJS, and the maze lives in WebAssembly. A call from JavaScript to Rust for each cell would cost too much. The spike #10 checked the other way: Rust fills a buffer and the page reads it as a `Uint8Array`, once for each frame.

The experiment was thrown away. A crate with `wasm-bindgen` 0.2.130 holds a maze of 200 by 200 cells, made by depth first with the seed 1, and one byte for each cell with its four passages as bits. The page has PixiJS, draws each cell as 3 by 3 pixels into a canvas, and uploads it as a texture. It ran 360 frames in headless Chromium 159 with software rendering, on an AMD Ryzen 5 7600X. The `.wasm` was built in release mode with `opt-level = "s"`, `lto` and `panic = "abort"`, and without `wasm-opt`.

## Decision

Give the page a buffer with one byte for each cell, and read it with one `Uint8Array` over the WASM memory in each frame. There is no call for each cell.

The buffer is filled when the maze changes, not in each frame.

## Why

The frames kept the rate of the screen. The gap between two frames was 16.7 ms in the mean, and 16.8 ms at the worst, so 60 frames in a second. There were 360 reads of the memory for 360 frames.

| Step of a frame | Mean | p99 | Max |
| --- | --- | --- | --- |
| Rust fills the buffer | 4.21 ms | 5.30 ms | 6.70 ms |
| The whole work of the frame | 4.58 ms | 6.10 ms | 7.20 ms |

The work that is not the fill is the read, the drawing of 360000 pixels into the canvas and the upload of the texture. It is about 0.4 ms. The fill is almost all the cost, because the experiment filled the buffer in each frame by asking the maze about every passage of every cell. A buffer that is filled only when the maze changes does not pay that cost in the frames where nothing changed.

The `.wasm` is 48369 bytes from the compiler and 31780 bytes after `wasm-bindgen`, and 11834 bytes with gzip. The compiler output was not run through `wasm-opt`, which was not installed.

## Consequences

- The criterion of a grid of 200 by 200 at 60 frames on a mid range phone is **not met by this measure**, because it was not made on a phone. The 60 frames are for a desktop processor. A phone that is four times slower would need 18 ms for a frame that fills the buffer each time, which is over 16.7 ms, and 1.6 ms for a frame that does not. That is why the buffer is filled only on change. A test on a real phone is still to do.
- The view over the memory is made again in each frame. The memory of WebAssembly can grow, and a view made before the growth stops working.
- The layout of the bytes is part of the interface with the game, so it has to be written down when the API of the bindings is made (#26). The experiment did not decide it, and its bits for the cells on the border are wrong because they count only the neighbors that exist.
- The size of the `.wasm` is measured for a maze of 200 by 200 and a depth first generator only. It grows with each algorithm that is added.
