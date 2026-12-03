# rust_stm32_blinky

Async embedded Rust blink demo for the **STM32 Nucleo-L476RG** board, built with
[Embassy](https://embassy.dev).

The green user LED (**LD2**, pin PA5) blinks, starting at 1 second on / 1 second off.
Each press of the blue user button (**B1**, pin PC13) changes the blink time:

```
1000 → 500 → 250 → 125 → 62 → 125 → 250 → 500 → 1000 ms → ...
```

That is, /2 four times, then x2 four times, and repeat. (1000 / 16 is rounded down
to 62 ms, because the times are whole milliseconds.)

Two things run at the same time: an async task blinks the LED, and the main function
sleeps until the button interrupt fires. The CPU sleeps whenever both are waiting.
The board sends log messages such as `button pressed, blink time: 500 ms` to your
terminal through the debug probe (defmt over RTT).

## Dependencies

| Crate | Purpose |
|---|---|
| `embassy-stm32` | Hardware layer (HAL) for all STM32 chips, selected here with the `stm32l476rg` feature; it implements `embedded-hal` 1.0 |
| `embassy-executor` | Runs the async tasks |
| `embassy-time` | Async timers (`Timer::after_millis`) |
| `cortex-m`, `cortex-m-rt` | CPU support and the startup code, which provides the reset handler and the linker script |
| `defmt`, `defmt-rtt` | Compact logging, sent through the debug probe |
| `panic-probe` | On a panic, prints the message through defmt and stops |

## Project layout

| File | Purpose |
|---|---|
| `src/main.rs` | Hardware setup, the blink task and the button handling |
| `src/blink_schedule.rs` | The sequence of blink times |
| `src/button.rs` | Waits for a press of the B1 button (interrupt-driven, debounced) |
| `.cargo/config.toml` | Build target (`thumbv7em-none-eabihf`), linker scripts, the `probe-rs` runner and the log level |

There is no `memory.x`: the `memory-x` feature of `embassy-stm32` generates the flash and
RAM layout for the selected chip.

## Hardware

- Nucleo-L476RG board
- Mini-USB **data** cable (charge-only cables do not work)

The Mini-USB port connects to the on-board **ST-LINK/V2-1** debugger, which powers the
board and programs the chip. Keep the factory jumper settings: both **CN2** jumpers
fitted, **JP5** on **U5V**.

## Setup

You need:
- the Rust toolchain
- the ARM Cortex-M4F target
- [probe-rs](https://probe.rs), which flashes the board through the ST-LINK
- a udev rule, so you can use the ST-LINK without `sudo`

### Arch Linux

```bash
# Rust toolchain and build dependencies
sudo pacman -S --needed rustup base-devel libusb usbutils
rustup default stable
rustup target add thumbv7em-none-eabihf

# probe-rs (installs probe-rs, cargo-flash, cargo-embed into ~/.cargo/bin)
cargo install probe-rs-tools --locked
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc

# udev rules for the debug probe
sudo curl -fL -o /etc/udev/rules.d/69-probe-rs.rules https://probe.rs/files/69-probe-rs.rules

# Arch has no "plugdev" group, but the rules use it: without the group,
# udev skips every rule line in the file
sudo groupadd -r plugdev
sudo usermod -aG plugdev $USER

# Restart udev so it loads the rules fresh. "udevadm control --reload" is not
# enough after adding the group, because the rules file itself did not change.
sudo systemctl restart systemd-udevd
```

Then **unplug and replug** the board.

### Ubuntu

```bash
# Build dependencies
sudo apt update
sudo apt install -y build-essential pkg-config libudev-dev libusb-1.0-0-dev curl usbutils

# Rust toolchain (rustup)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup target add thumbv7em-none-eabihf

# probe-rs (installs probe-rs, cargo-flash, cargo-embed into ~/.cargo/bin)
cargo install probe-rs-tools --locked

# udev rules for the debug probe (Ubuntu already has the plugdev group)
sudo curl -fL -o /etc/udev/rules.d/69-probe-rs.rules https://probe.rs/files/69-probe-rs.rules
sudo usermod -aG plugdev $USER
sudo udevadm control --reload
sudo udevadm trigger
```

Then **unplug and replug** the board. If the probe is still not accessible, log out and
back in so your new `plugdev` group membership takes effect.

### Check the setup

```bash
lsusb | grep -i 0483      # expect: STMicroelectronics ST-LINK/V2.1
probe-rs list             # expect the ST-Link, without "(inaccessible)"
```

## Build, flash and run

All commands are run from the project folder.

```bash
# Build only
cargo build --release

# Build, flash and show the log output; press Ctrl+C to detach (recommended)
cargo run --release

# Build, flash, reset the chip, then exit (no log output)
cargo flash --release --chip STM32L476RGTx --connect-under-reset
```

The program stays in flash and starts on every power-up or press of the black **RESET**
button (B2).

While the debugger is connected, the **LD1 (COM)** LED alternates red and green. This
is normal. `cargo run` keeps the connection open to show log output, so it does not
exit by itself.

## Viewing logs

The `info!` messages in the code are shown by `cargo run`, in the same terminal:

```bash
cargo run --release
```

Example output (the exact format may vary):

```
0.000000 [INFO ] blink time: 1000 ms
3.214577 [INFO ] button pressed, blink time: 500 ms
```

The number at the start of each line is seconds since the chip started.

**How it works:**
- `info!` uses [defmt](https://defmt.ferrous-systems.com), which sends only a short ID
  plus the values. The message text stays in the program file on your PC.
- The data goes over the same USB cable, using **RTT**: the chip writes it to a buffer
  in its RAM, and probe-rs reads the buffer through the ST-LINK.
- probe-rs looks up each ID in the program file and prints the full message.

**Notes:**
- `cargo flash` shows no logs, because it disconnects right after flashing.
- To watch a program that is already running, without flashing it again:
  ```bash
  probe-rs attach --chip STM32L476RGTx target/thumbv7em-none-eabihf/release/rust_stm32_blinky
  ```
  If it fails to connect, add `--connect-under-reset`. This restarts the program.
- The log level is set by `DEFMT_LOG` in `.cargo/config.toml`. Change it to `debug` or
  `trace` to also see Embassy's internal messages. The level is applied at compile time,
  so rebuild after changing it.

## Troubleshooting

| Symptom | Fix |
|---|---|
| `probe-rs: command not found` | Add `~/.cargo/bin` to your `PATH`. Don't use `sudo probe-rs`: `sudo` doesn't search your `PATH`. |
| Probe listed as `(inaccessible)` | The udev rules are missing or not applied: see Setup, then replug the board. On Arch, check that the `plugdev` group exists (`getent group plugdev`). |
| Check the rules file | `udevadm verify /etc/udev/rules.d/69-probe-rs.rules` should report `Success: 1`. |
| `JtagNoDeviceConnected` or `SwdDpWait` when flashing | The probe works but the running program blocks the debug connection. Add `--connect-under-reset`: the `cargo run` runner already uses it. As a fallback, hold the black RESET button, start flashing, and release it when "Flashing" appears. |
| Probe not listed at all | Try another cable; it may be charge-only. Watch `dmesg -w` while plugging the board in. |
| probe-rs warns the ST-LINK firmware is old | Update it with ST's ST-LINK upgrade tool (`stsw-link007`) or STM32CubeProgrammer. |
