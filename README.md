# rust_stm32_blinky

Bare-metal Rust blink demo for the **STM32 Nucleo-L476RG** board.

The green user LED (**LD2**, pin PA5) blinks, starting at 1 second on / 1 second off.
Each press of the blue user button (**B1**, pin PC13) changes the blink time:

```
1000 → 500 → 250 → 125 → 250 → 500 → 1000 ms → ...
```

That is, /2 three times, then x2 three times, and repeat.

## Project layout

| File | Purpose |
|---|---|
| `src/main.rs` | Hardware setup and the main loop |
| `src/blink_schedule.rs` | The sequence of blink times |
| `src/button.rs` | Reads the B1 button and detects each new press |
| `memory.x` | Flash and RAM layout of the STM32L476RG, used by the linker |
| `.cargo/config.toml` | Build target (`thumbv7em-none-eabihf`) and the `probe-rs` runner |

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

# Build, flash, reset the chip, then exit (recommended)
cargo flash --release --chip STM32L476RGTx

# Build, flash and stay attached to the chip; press Ctrl+C to detach
cargo run --release
```

The program stays in flash and starts on every power-up or press of the black **RESET**
button (B2).

While the debugger is connected, the **LD1 (COM)** LED alternates red and green. This
is normal. `cargo run` keeps the connection open, waiting for log output from the chip,
so it does not exit by itself.

## Troubleshooting

| Symptom | Fix |
|---|---|
| `probe-rs: command not found` | Add `~/.cargo/bin` to your `PATH`. Don't use `sudo probe-rs`: `sudo` doesn't search your `PATH`. |
| Probe listed as `(inaccessible)` | The udev rules are missing or not applied: see Setup, then replug the board. On Arch, check that the `plugdev` group exists (`getent group plugdev`). |
| Check the rules file | `udevadm verify /etc/udev/rules.d/69-probe-rs.rules` should report `Success: 1`. |
| Probe not listed at all | Try another cable; it may be charge-only. Watch `dmesg -w` while plugging the board in. |
| probe-rs warns the ST-LINK firmware is old | Update it with ST's ST-LINK upgrade tool (`stsw-link007`) or STM32CubeProgrammer. |
