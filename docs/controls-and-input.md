# Mouse & Keyboard

Mouse and keyboard support is ported from Darner. It is turned on in the
launcher's Controls tab or with `darner_mouse = on` in `options.ini`
(`LARP_MNK=1` as an environment variable).

---

## Capturing and releasing the mouse

While mouse and keyboard is on, the mouse is captured (hidden, kept in the
window) in gameplay and let go on pause menus, the map, the F10 menu and
when the window loses focus.

| Action | Key |
|---|---|
| Let the mouse go / take it back | **F6** |
| Take the mouse back | **Left-click** in the window |
| Sensitivity down / up (15% per step) | **`[`** / **`]`** |

The mouse turns the camera 1:1 through Windows raw input — no pointer
speed or acceleration. The base sensitivity is `LARP_MOUSE_SENS` (default
`0.0015` radians per count). `LARP_MOUSE_INVERT_Y=1` inverts the vertical
axis.

---

## Default keys

The table below shows the built-in keys (Darner's stand-in table). A key
that `bindings.ini` binds drives only what the file says.

The letters are matched **by where they sit on the keyboard** (by scan
code), not by what the layout prints: on every layout the same keys are
under the same fingers. On AZERTY, for example, WASD becomes ZQSD.

### On foot / as a passenger

| Action | Default key | Gamepad |
|---|---|---|
| Move | `W` `A` `S` `D` | Left stick |
| Camera | Mouse *(or `I` `J` `K` `L`)* | Right stick |
| Shoot | Left mouse button *(or `C`)* | RT |
| Aim | Right mouse button *(or `Z`)* | LT |
| Confirm | `Shift` / `Enter` | A |
| Reload / back | `R` / `Backspace` | B |
| Jump / action | `Space` *(or `X`)* | X |
| Enter / exit vehicle | `F` *(or `Y`)* | Y |
| Weapon wheel | `Tab` | LB |
| Cover | `Q` / `E` | RB |
| Sprint / crouch | `Ctrl` | LS (left stick click) |
| Look behind | `H` / Middle mouse button | RS (right stick click) |
| Pause / map | `Esc` | Menu |
| Camera mode | `V` | View |
| D-pad | Arrow keys | D-pad |

### Driving

### Controls Profiles (`profile = classic` in `controls.ini`)
Upstream stock `larp` offers a **Classic PC** layout in which every game action maps to the key-cap the in-game prompt shows. Set `profile = classic` in `controls.ini` to switch this fork's defaults onto that layout (leave it unset, or set `modern`, to keep the table above):
- **Sprint** — `Left Shift` sends **L3** (stick click), the game's own sprint action
- **Jump / Handbrake** — `Space` sends **A**
- **Crouch / Back** — `Left Ctrl` sends **B** (`Backspace` also sends B)
- **Melee** — the `B` key sends **X**
- **Focus / Special** — `CapsLock` sends **LS + RS** together (one key, both stick clicks)
- **Map** — `M` opens the map via **View** (stock prompt), and the **middle mouse click** serves take cover (`RB`) instead of R3
Explicit rows (`sprint = ...`, `jump = ...`, ...) still override whichever profile you pick, so you can mix the classic baseline with individual rebinds. An unknown profile value logs a warning and keeps the modern layout.

### Showing PC Key-Cap Button Prompts In-Game
To replace in-game Xbox controller icons with PC Keyboard key caps, set in `Larp\bin\launch.ps1`:
```powershell
$env:LARP_PROMPTS = 'keys'
While driving, `W` and `S` are the throttle and brake (RT, LT) instead
of moving the left stick. The Shift and Ctrl stick-click entries in the
built-in table are off (the bindings file's keys still work). The mouse
buttons become RB (left) and LB (right) instead of RT and LT.

---

## Customizing keys (`bindings.ini`)

The file `bindings.ini` in the package folder (beside `options.ini`) lets
you rebind every key. The format is Darner's:

```ini
; Darner / larp-amd bindings file.
; Letters are QWERTY positions: the key where Q sits on a US keyboard,
; whatever your layout prints there (A on AZERTY, Q on QWERTZ).
; See the note on non-QWERTY layouts below.

Sensitivity = 0.135
MoveUp = W
MoveDown = S
MoveLeft = A
MoveRight = D
RT = Mouse1
LT = Mouse2
A = Shift, Enter
B = R, Backspace
X = Space
Y = F
LB = Tab
RB = Q
LS = Ctrl
RS = Mouse3
Menu = Esc
View = V
DpadUp = Up
DpadDown = Down
DpadLeft = Left
DpadRight = Right
```

A key the file binds drives only what the file says — the built-in table
is overridden for that key. Multiple keys on one line are separated by
commas (`A = Shift, Enter`).

### Available key names

| Name | Key |
|---|---|
| A single letter or digit | That key (by position — see below) |
| `Mouse1`, `Mouse2`, `Mouse3` | Left, right, middle mouse button |
| `Mouse4`, `Mouse5` | Side mouse buttons |
| `Shift`, `Ctrl`, `Alt` | Either side |
| `Enter`, `Backspace`, `Tab`, `Esc`, `Space` | Those keys |
| `Up`, `Down`, `Left`, `Right` | Arrow keys |
| `0x__` | A virtual-key code in hex |

1. **Close DS4Windows and Steam completely** before launching! Both tools intercept or create virtual Xbox controllers that conflict with native HID polling.
2. Connect your DualSense or DualShock 4 via USB or Bluetooth and launch `series-s.cmd` or `series-x.cmd`.
3. **PlayStation Prompts** (`Cross`, `Circle`, `Square`, `Triangle`, `L1`–`R2`, `Touchpad`) activate **automatically** when `LARP_PROMPTS=auto` detects a PlayStation controller.
4. **Adaptive Triggers** are on by default (`LARP_DS_TRIGGERS=auto`: enabled whenever a PlayStation pad is connected, like upstream larp). Set `LARP_DS_TRIGGERS=0` in `launch.ps1` to keep the title's stock triggers, or `1`/`on` to force them on.
5. **Optional Customization** (in `Larp\bin\launch.ps1`):
   - `$env:LARP_DS_LIGHTBAR = 'FF0080'` (hex RGB color, or `'off'` to turn off the LED bar)
   - `$env:LARP_DS_TRIGGER_RUMBLE = '1'` (mirrors game rumble motors onto adaptive triggers)
   - `$env:LARP_PROMPTS = 'xbox'` (if you prefer Xbox ABXY icons on a PlayStation pad)
### Available binding targets

**Buttons:** `A`, `B`, `X`, `Y`, `LB`, `RB`, `LS`, `RS`, `Menu`, `View`,
`DpadUp`, `DpadDown`, `DpadLeft`, `DpadRight`

**Axes:** `LT`, `RT`, `MoveLeft`, `MoveRight`, `MoveDown`, `MoveUp`,
`LookLeft`, `LookRight`, `LookDown`, `LookUp`

`Sensitivity` is accepted (Darner's setting) but not used — the mouse has
its own sensitivity (`LARP_MOUSE_SENS`, or `[` and `]` in game).

### Bindings-only mode

With `bindings_only = on` in `options.ini` (`LARP_BINDINGS_ONLY=1`), only
the keys in `bindings.ini` are active — the built-in stand-in table is
off.

---

## Non-QWERTY layouts (AZERTY, QWERTZ, ...)

Letters in `bindings.ini` name the key **by its position on a US QWERTY
keyboard**, so the same file puts the same keys under the same fingers on
every layout:

1. Create a **`mods`** folder inside your `Larp\` folder (`Larp\mods\`).
2. Drop your trainer `.dll` or `.asi` (e.g., `worldsmith.dll`) into `Larp\mods\`.
3. **Z-ROX Controller Hold (`LARP_TRAINER=1`):** When `LARP_TRAINER=1` is set, `larp.exe` maps the shared Z-ROX memory page (`0x5A52_4F58_0000`) so navigating the Z-ROX menu on a gamepad pauses D-Pad / A / B / LB / RB inputs in-game automatically.
4. Set `$env:LARP_NO_MODS = '1'` if you want to temporarily boot with all mods disabled.
5. To switch a single mod off, put its file name on a line of `disabled.txt` in the same `mods\` folder (`#` starts a comment). With `LARP_MOD_MENU=1`, the F10 menu has a **Mods** page that lists each mod with loaded / failed (Windows error) / disabled and edits `disabled.txt` for you; a change takes effect at the next start. `disabled.txt` works without `LARP_MOD_MENU`; a name listed in any mods folder's list is skipped everywhere, and only a line that starts with `#` or `;` is a comment.
| You type in the file | The key it means | On AZERTY that key prints |
|---|---|---|
| `W` | second key, top row | Z |
| `A` | second key, home row | Q |
| `Q` | first key, top row | A |

This means `RB = Q` binds cover to the key AZERTY prints **A** (the
physical key where Q sits on QWERTY), not to the key printed Q. The key
printed Q on AZERTY is at the QWERTY A position, so it is the movement-
left key.

Keys that are not in the letter table (M, V, G, numbers, arrow keys, Shift,
Ctrl, Alt, mouse buttons) are matched by what the layout gives them.

The keyboard prompts shown in-game (`prompts = keys` in `options.ini`)
display the letter your layout actually prints on each key, not the
QWERTY letter.

---

## Button prompts

Set in `options.ini` or in the launcher's Controls tab:

| `prompts =` | What is shown |
|---|---|
| `auto` (default) | Key caps with mouse and keyboard on, PlayStation symbols with a PlayStation pad connected, else Xbox |
| `keys` | PC keyboard key caps |
| `playstation` | PlayStation symbols |
| `xbox` | Xbox buttons |

---

## Mouse buttons by seat

| Seat | Left mouse | Right mouse | Middle mouse |
|---|---|---|---|
| On foot / passenger / flying | RT (shoot) | LT (aim) | RS |
| Driving | RB | LB | RS |

While the weapon wheel is open, the mouse pushes the right stick toward
where it moves (`LARP_WHEEL_SENS`, default `0.008`).

---

## `options.ini` settings for mouse and keyboard

| Setting | Values | What it does |
|---|---|---|
| `darner_mouse` | `default`, `on`, `off` | Mouse and keyboard on or off (default follows the launcher / F10 menu) |
| `bindings_only` | `off` (default), `on` | Only the keys in `bindings.ini`, no built-in table |
| `prompts` | `auto`, `keys`, `playstation`, `xbox` | Button prompt style |
