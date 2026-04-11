# Chip8

A [Chip8](https://en.wikipedia.org/wiki/CHIP-8) emulator written in Rust using SDL3

## Building

Building requires cargo and libsdl3 for the program to link with

```shell
$cargo build --release
```

## Configuring

Quirks, keymaps and instructions per second can be configured in a config file in the program's root directory. 
The file is case insensitive and any of the following formats can be used: 
Toml, Json, Yaml, Ini, Ron, Json5, Corn

```Toml
# config.Toml example

# Instruction Per Second
ips = 900 # Default: 700

[Quirks]
# Whether instructions FX55 and FX65 should increment 
# the register I or not
IncrementI = true # Default: false

# Whether instructions 8XY6 and 8XYE should set VY or ignore it
SetY = false # Default: true

# Whether instructions 8XY1, 8XY2 and 8XY3 reset VY or ignore it
VfReset = true # Default: true

# Whether instruction BNNN is treated as NNN or [NNX](https://tobiasvl.github.io/blog/write-a-chip-8-emulator/#bnnn-jump-with-offset)
NNX = true # Default: false

# Chip8       Keyboard default
# 1 2 3 C     1 2 3 4
# 4 5 6 D     Q W E R
# 7 8 9 E     A S D F
# A 0 B F     Z X C V

[Keys]
1 = "y" # Default: 1
4 = "." # Default: Q
pause = "o" # Default: p
mute = "j" # Default: m
reset = "g" # Default: t
```

## License
[GPLv3](https://choosealicense.com/licenses/gpl-3.0/)
