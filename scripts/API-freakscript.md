# ACMS scripting in FreakScript

Scripts are written in [FreakScript](https://github.com/FREAK-lang-dev/freakscript). A script
can add commands, filters and tools to ACMS. What a script adds shows up next to the built-in
things: in the command palette, in the Scripts menu, in the Tools panel, and it can be given a
shortcut in the keymap file.

The API does what the Lua API of the original ACMS mk3 does, spelled the way FreakScript
does things. "Coming from Lua" at the end lists the differences.

## Where scripts live

- The examples in this folder come with the application and are always loaded.
- Your own scripts go in the `scripts` folder of the configuration directory. The Script
  Console names the folder when the application starts. On Linux it is
  `~/.config/acms-mk3/scripts`.
- Every file ending in `.fks` in that folder is loaded, in order of name.
- A file of yours with the same name as an example (`outline.fks`, say) replaces the example.
- **Scripts → Reload Scripts** loads everything again without restarting. Do this after you
  change a file.

Each file has its own global variables, tasks and shapes. A variable you set in one script is
not visible in another.

## The Script Console

The Script Console panel shows what scripts print and what went wrong, with the file and line.
The line at the bottom runs FreakScript: type an expression to see its value, or a statement to
run it. Variables you set there stay until the scripts are reloaded.

```fks
app::active_sprite()?.width()
app::set_fg_color("#ff8800")
for each (i, layer) in app::active_sprite()?.layers().enumerate() { say "{i} {layer.name} {layer.kind}" }
```

## What a script cannot do

Scripts are sandboxed. They have FreakScript's own library (words, lists, maps, `math`). They
cannot read files, run programs, use the network or load other modules.

- **Files:** a script can only name files inside a folder you picked for it; see
  `app::choose_folder`.
- **Commands:** a script can run the commands that work on sprites, but not the ones that
  reach past them; see "Commands".
- **Time:** a script that runs for more than 10 seconds is stopped. Time you spend in a dialog
  or a file dialog does not count; time a command takes does.
- **Memory:** a script that uses more than 192 MB is stopped. Pictures a script holds
  (`cel.image()`, `image.clone()`) may take 512 MB together; let go of the ones you no longer
  need.
- **Sprites:** a script may not open a sprite while 16 are open.
- **Ids:** a script cannot register a command with the id of one of the application's own
  commands; a script that tries does not load.
- **Printing:** what a script prints in one run is cut off after 1 MB.
- **Undo:** a transaction may not grow larger than the undo history can hold.

An error in a script never takes the application down: the script stops, the error is shown,
and whatever the script had changed inside a transaction is taken back.

## Counting

Everything counts from 0: pixel positions (`(0, 0)` is the top left pixel of the canvas),
frames, and places in lists. Commands count frames and tags from 0 too, so the numbers are the
same everywhere. The timeline shows them counted from 1.

## Colours

A colour has the fields `r`, `g`, `b` and `a`, each from 0 to 255.

```fks
pilot red = Color::rgb(255, 0, 0)
pilot faint = Color::rgba(255, 0, 0, 64)
pilot teal = Color::hex("#008080")   -- or "008080", or with alpha: "#00808080"
say "{red.r} {red == Color::hex("#ff0000")} {teal.to_hex()}"
```

Wherever a colour is expected you can also give hex text: `cel.set_pixel(0, 0, "#ff0000")`.
Two colours are equal with `==` when all four fields are equal.

## `app`

What may be missing comes as a `maybe`: use `?` to leave the task when there is nothing,
`or else` for something in its place, or `unwrap()` when you know it is there.

| | |
|---|---|
| `app::active_sprite()` | The sprite being edited, or `nobody` if none is open. |
| `app::active_layer()` | The selected layer, or `nobody`. |
| `app::active_frame()` | The number of the frame being shown, or `nobody`. |
| `app::active_cel()` | The cel of the selected layer in the frame being shown. `nobody` if the selected layer is a group or a reference layer. |
| `app::fg_color()`, `app::bg_color()` | The primary and secondary colour. |
| `app::set_fg_color(color)`, `app::set_bg_color(color)` | Change them. |
| `app::command(id)`, `app::command_with(id, params)` | Runs a command. See "Commands". |
| `app::transaction(name, work)` | Runs `work`; everything it changes is one undo step called `name`. |
| `app::choose_folder(title)` | Asks the user for a folder. Gives back its path, or `nobody` if they cancel. |
| `app::join_path(folder, name)` | Puts a folder and a file name together. |

`fail(message)` stops the script and shows the message in a dialog, without the file and line
that `curse` adds.

### Transactions

Every change a script makes to the sprite can be undone. Outside a transaction, each change is
an undo step of its own, so a script that sets 100 pixels leaves 100 steps. Wrap the work in a
transaction to make it one:

```fks
app::transaction("Diagonal", || {
    pilot cel = app::active_cel()?
    for each i in 0..8 { cel.set_pixel(i, i, app::fg_color()) }
})
```

- Commands run inside the transaction become part of the same undo step.
- If the task is cursed, everything it did is taken back and the script stops.
- A transaction inside a transaction is part of the outer one.
- A dialog cannot be shown inside a transaction. Ask first, then change.

### Commands

`app::command(id)` runs a command of the application, the same ones the menus and shortcuts
run. `app::command_with(id, params)` gives it a map of named values.

Scripts may run the commands that work on the sprite and the tools: those whose ids start
with `brush.`, `cel.`, `color.`, `doc.`, `frame.`, `ink.`, `layer.`, `onion.`, `palette.`,
`pattern.`, `playback.`, `preview.`, `select.`, `selection.`, `slice.`, `sprite.`,
`symmetry.`, `tag.`, `tile.`, `timeline.` or `tool.`, and undo, redo, clear, the history,
zoom and pan, the grid, and opening, importing, exporting and *Save As* with a `path`. They
may not save over a file without a path, use the clipboard, change preferences or shortcuts,
run, reload or type into scripts, recover or discard autosaved sprites, close sprites or quit.

```fks
app::command("layer.new")
app::command_with("brush.set_size", { "size": 3 })
app::command_with("color.set_primary", { "color": Color::rgb(255, 128, 0) })
app::command_with("frame.goto", { "frame": 0 })
```

The command palette lists the commands by name; the ids are the ones used in the keymap file.
A command that cannot run stops the script. A command that needs something from the user, like
a file name, opens its dialog after the script has finished.

A command registered by a script is run the same way: `app::command("example.outline")`.

### Files

A script cannot read or write files by itself. It can run the commands that do, and it may
give them a `path` only inside a folder the user has just picked:

```fks
pilot folder = app::choose_folder("Export to")?   -- nobody if they cancelled, which ends the script here
app::command_with("file.export_png", { "path": app::join_path(folder, "sprite.png"), "scale": 4 })
```

The permission lasts until the script finishes (a script waiting for a dialog keeps it).
A `path` anywhere else is refused, and so is the folder itself: some commands write files
next to the one they are given. A link inside the folder that leads out of it is not
followed. A folder can only be asked for by a command the user runs, not while scripts load
or from a tool, and at most 4 times in one run.

On Linux the folder is picked with `zenity` or `kdialog`, whichever is installed.

## The sprite

`app::active_sprite()` always means the sprite that is active right now. Change the sprite
through cels, or with commands.

| | |
|---|---|
| `sprite.width()`, `sprite.height()` | The size of the canvas in pixels. |
| `sprite.layers()` | The layers, bottom to top, groups before what is in them. |
| `sprite.frames()` | The frames. Each has `duration`, in milliseconds. `sprite.frames().length()` is how many there are. |
| `sprite.palette()` | The colours of the palette. |
| `sprite.tags()` | The tags. Each has `name`, `from`, `to` (frame numbers), `direction` (`"forward"`, `"reverse"` or `"pingpong"`) and `color`. |
| `sprite.selection()` | `nobody` if nothing is selected. Otherwise `x`, `y`, `width`, `height` of the box around the selection, and `selection.contains(x, y)`. |

What you read is a copy made at that moment. Read it again after the sprite has changed.

### Layers

A layer has `id`, `name`, `kind` (`"image"`, `"group"`, `"tilemap"` or `"reference"`),
`visible`, `opacity` (0 to 255) and `locked`.

`layer.cel(frame)` is the cel of that layer in a frame, `layer.active_cel()` the one in the
frame being shown. Both are `nobody` for groups and reference layers, which have no cels.

### Cels

A cel is the picture of one layer in one frame.

| | |
|---|---|
| `cel.get_pixel(x, y)` | The colour at a canvas position. Transparent where nothing is drawn, and outside the canvas. |
| `cel.set_pixel(x, y, color)` | Sets one pixel. Outside the canvas nothing happens. |
| `cel.image()` | A copy of the whole picture, as an image the size of the canvas. |
| `cel.set_image(image)` | Replaces the picture with an image, which must be the size of the canvas. |

Like the drawing tools, scripts only change pixels inside the selection, if there is one, and
a locked layer refuses changes. Positions with fractions are rounded down.

Three things to know:

- **Linked cels share one picture.** Changing one changes all of them. A script that goes
  through every frame should read all the pictures first and write them afterwards; see
  `mirror_sprite.fks`.
- **A tilemap layer is made of tiles.** Drawing on it changes the tile, and with it every
  place the tile is used.
- **`set_pixel` is for a few pixels.** To change a whole picture, get the image, change it,
  and set it once.

### Images

An image is a picture that belongs to the script. Changing it changes nothing in the sprite
until it is given to `cel.set_image`.

| | |
|---|---|
| `image.width`, `image.height` | |
| `image.get_pixel(x, y)` | Transparent outside the image. |
| `image.set_pixel(x, y, color)` | Does nothing outside the image. |
| `image.clone()` | A copy. |

## Adding a command

```fks
register_command("my.clear_corner", "Clear the Corner", || {
    pilot cel = app::active_cel() or else fail("Select an image layer first.")
    app::transaction("Clear the Corner", || cel.set_pixel(0, 0, Color::rgba(0, 0, 0, 0)))
})
```

- The first word is the id, which must not be the id of another command. A prefix of your own
  keeps it apart.
- The second is the name the palette and the menu show; `""` shows the id.
- Use a transaction if the command changes the sprite, so that it is one undo step.

## Adding a filter

A filter changes the picture of the active cel. The task is given a copy of the picture. It
changes that copy, or gives back another image. The result is written back as one undo step,
inside the selection if there is one. A filter is a command and is run like one.

```fks
register_filter("my.invert", "Invert", |image| {
    for each y in 0..image.height {
        for each x in 0..image.width {
            pilot c = image.get_pixel(x, y)
            if c.a > 0 { image.set_pixel(x, y, Color::rgba(255 - c.r, 255 - c.g, 255 - c.b, c.a)) }
        }
    }
})
```

## Adding a tool

A tool is told what the pointer does on the canvas. Everything it draws between the button
going down and coming up is one undo step, and Escape takes it back.

```fks
task dot(event) { app::active_cel()?.set_pixel(event.x, event.y, event.color) }

register_tool("my_dots", "Dots", { "down": dot, "move": dot })
```

The map holds the tasks for `"down"`, `"move"` and `"up"`; each can be left out. The tool
appears in the Tools panel and gets the command `tool.<id>`. The `event` has:

| | |
|---|---|
| `x`, `y` | The canvas pixel under the pointer. It can lie outside the canvas. |
| `button` | `"primary"` or `"secondary"`: the button that started the stroke. |
| `color` | The primary colour for the primary button, the secondary colour for the other. |
| `shift`, `ctrl`, `alt` | Whether the key is held. |

A tool cannot show a dialog. If a tool is cursed, the stroke is taken back and the rest of it
is ignored.

## Dialogs

A command can ask for values before it does its work.

```fks
pilot answer = Dialog::new("Grid")
    .number("size", "Cell size", 8, 1, 64)
    .color("ink", "Colour", app::fg_color())
    .text("name", "Name", "grid")
    .check_box("dotted", "Dotted", false)
    .dropdown("where", "Draw on", ["This frame", "Every frame"])
    .show()?   -- nobody if the user cancelled, which ends the script here
say "{answer["size"]} {answer["ink"].to_hex()} {answer["name"]} {answer["dotted"]} {answer["where"]}"
```

`show` waits until the user answers. It gives back a map with one value for every id, or
`nobody` if the dialog was cancelled.

| Field | Value in the answer |
|---|---|
| `number(id, label, value, lowest, highest)` | a whole number |
| `decimal(id, label, value, lowest, highest, decimals)` | a number with so many digits after the point |
| `color(id, label, value)` | a colour |
| `text(id, label, value)` | a word |
| `check_box(id, label, value)` | `true` or `false` |
| `dropdown(id, label, options)` | the chosen option; the first to begin with |
| `dropdown_at(id, label, options, chosen)` | the same, with another one chosen to begin with |

The label is the text shown next to a field; `""` shows the id. A dialog has at most 64
fields, a dropdown at most 256 options, and each piece of text in a dialog at most 4096 bytes.

A dialog can be shown from a command and from the console. It cannot be shown while a script
file is loading, inside a transaction, in a filter, or from a tool.

## The examples

| File | What it adds | What it shows |
|---|---|---|
| `outline.fks` | Outline (filter) | reading and changing an image |
| `palette_swap.fks` | Palette Swap… (command) | a dialog, and changing every cel as one undo step |
| `mirror_sprite.fks` | Mirror Sprite (command) | working on all layers and frames, with linked cels |
| `export_tags.fks` | Export Every Tag as a GIF… (command) | asking for a folder and running export commands |
| `spray.fks` | Spray (tool) | a tool |

## Coming from Lua

- `app.active_sprite` and the like are tasks here (`app::active_sprite()`), and give back a
  `maybe` instead of `nil`.
- Frames and lists count from 0, not 1.
- `sprite.width`, `sprite.layers` and so on are tasks too: `sprite.width()`.
- Registering takes the id, the name and the task one after the other instead of a table.
- An error ends the whole run: there is no `pcall`.
