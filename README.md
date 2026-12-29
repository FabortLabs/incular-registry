<img src="server/src/assets/icon.svg" alt="" width="56" height="56">

# Incular UI

Components for [Incular](https://github.com/FabortLabs/incular) apps that you
copy instead of depend on. `cargo incular add` puts a component's source in
your app, and from then on it is your code: restyle it, trim it, change how it
behaves.

```sh
cargo incular add button dialog
```

```rust
mod ui;

use incular::prelude::*;
use ui::{button::Button, theme::Theme};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let count = Signal::new(0_u32);
    let app = Application::new(move |_| {
        let presses = count.clone();
        let button = Button::new(format!("Pressed {} times", count.get()))
            .on_press(move || presses.update(|count| *count += 1));
        Directionality::new(
            TextDirection::Ltr,
            // Around the whole app: components read their colors from it.
            Theme::light().scope(Center::new(button)),
        )
        .into()
    })?;
    incular::run(app)?;
    Ok(())
}
```

`Theme` in `ui/theme.rs` holds every color, radius and text style. Change it
there and every component follows.

Code and other fixed-width text use the font that the app registers as `Mono`,
or else the system's. Browsers have none to offer, so bring one for the web:

```rust
incular::text::register_application_font_as("Mono", include_bytes!("../fonts/JetBrainsMono-Regular.ttf"));
```

## Components

Buttons, fields, pickers, menus, dialogs, tables, boards and more. The site at
<https://fabortlabs.github.io/incular-registry/> shows them all: each example
runs in the page, beside its code and the command to add it. It also finds
icons in every library, and edits the theme.

One window has all examples, too:

```sh
cargo run --bin gallery
```

They work with the keyboard and screen readers, in light and dark, and are
tested for it: see `components/tests`.

### Icons

305,562 icons from 222 libraries, by maker: Lucide, Heroicons, Google, Tabler,
Phosphor, Font Awesome, Microsoft and 144 more.

```sh
cargo incular icons                   # the libraries, by maker
cargo incular icons house             # icons with "house" in their name
cargo incular add icons/lucide/house icons/heroicons/bell
```

Each library's icons go in one file, as constants. Only the icons you add are
in your app, and `vector` draws them sharply at any size:

```rust
use ui::{icons::lucide, vector::vector};

let house = vector(lucide::HOUSE, 24.0, theme.foreground);
```

Icons with colors of their own keep them; the others take the one you give.
Animated icons are still pictures, and blurs are drawn as many thin outlines.

The libraries have different licences. `add` says what each asks for, and the
file it writes names the author and the licence. A few do not allow commercial
use or are under the GPL. Logos are also their owners' trademarks.

### Groups

Components ported from another library are in a group named after it:

```sh
cargo incular add magicui/marquee evilcharts/bar_chart
```

They end up in `ui/magicui/marquee.rs` and so on. `components/src/ui/<group>/mod.rs`
says where a group comes from. Each ported file ends with the licence of the
original, which has to stay there.

## What is in here

| Path | |
| --- | --- |
| `components/src/ui` | The components. These files are what apps receive. |
| `components/src/previews` | The examples of each component, one function each. |
| `components/src/ui/icons` | Icons for the examples only. Components take theirs from the app. |
| `components/previews` | Those examples as images, drawn by the tests. |
| `icons` | The importer of icon libraries, and the list of them in `sets.toml`. |
| `server` | Checks the components, builds the registry and its site, and serves both. |
| `demo` | The examples as WebAssembly, for the site. |
| `browser` | Tests of the site in Chrome. |

### Add a component

1. Write `components/src/ui/<name>.rs` and declare it in `ui/mod.rs`. The first
   paragraph of its module documentation is its description. What it imports
   through `super::` and from other crates is what `add` brings along, so there
   is no metadata to keep in step.
2. Write its examples in `components/src/previews/<name>.rs` and list them in
   `previews/mod.rs`. `pub fn preview() -> Widget` is the main one. Each variant,
   size or state gets a function of its own, with its title as documentation and
   maybe a paragraph about it. The site shows and runs every one apart, with the
   imports and helpers that it uses. A component without examples is a
   foundation: shared code that others bring in.
3. Test it in `components/tests/suite`, then draw its images:

   ```sh
   UPDATE_PREVIEWS=<name> cargo test -p incular-registry-components
   ```

   This draws the components whose name starts with `<name>`; with `1`, all.

For a component of a group, use `ui/<group>/<name>.rs` and
`previews/<group>/<name>.rs`. The documentation of the group's `mod.rs` is its
title and, after an empty line, its description. Only port code whose licence
allows it, and keep its notice at the end of the file.

### Update the icons

The libraries come from the npm package `@iconify/json`. To take a newer one,
change its version, address and digest in `icons/sets.toml` and in the
`Dockerfile`, then import it:

```sh
curl -Lo iconify.tgz https://registry.npmjs.org/@iconify/json/-/json-2.2.573.tgz
cargo run --release -p incular-registry-icons -- iconify.tgz --out dist
```

The importer draws every icon twice, from its SVG and from what it made of it,
and stops if they differ. `icons/licences` has the notices that must stay with
the icons of a library.

### Work on the site

The pages are in `server/src/pages`, their scripts and style sheet in
`server/src/assets`. With the live examples and, if you like, the icons:

```sh
demo/build.sh dist
cargo run -p incular-registry -- serve --extras dist
```

Then test it. `CHROME` is the path of another Chrome or Chromium than the one
that is installed:

```sh
cd browser && npm ci && npm test
```

## Host a registry

A registry is a set of static files, so any web host will do:

```sh
cargo run -p incular-registry -- build --out dist
```

Import the icons and build the live examples to the same directory first, and
the site has them. `--url` is the address it will have.

CI does this on every push to `master` and puts the result on the `dist`
branch, which GitHub Pages can publish: in the repository's settings, under
Pages, deploy from the branch `dist` and the directory `/ (root)`. To run it as a service instead, with revalidation, compression and
`/healthz`:

```sh
cargo run -p incular-registry -- serve --listen 127.0.0.1:8080 --extras dist
docker build -t incular-registry . && docker run -p 8080:8080 incular-registry
```

Point the command line at your own with `--registry <url or directory>`, or in
the app's `Incular.toml`:

```toml
[registry]
url = "https://registry.example.com"
```

### Format

| File | |
| --- | --- |
| `v1/index.json` | The groups, and the name, title, description and kind of every item. |
| `v1/items/<name>.json` | One item: its files with SHA-256 digests, the items and crates it needs, and the Incular version it works with. |
| `v1/icons/index.json` | The icon libraries: maker, category, author, licence and size of each. |
| `v1/icons/names.json` | The names of every library's icons. |
| `v1/icons/<library>/index.json` | One library: its icons, their other names, its notice, and the first icon in each piece. |
| `v1/icons/<library>/<n>.json` | A piece of the library: drawings by name. |

`server/src/schema.rs` defines the first two, `icons/src/publish.rs` and
`icons/src/icon.rs` the others. Clients ignore fields they do not know;
anything that would break them gets a new version in the path.

The site has some files of its own: `llms.txt` lists the components for
programs that read, with a Markdown page for each, and `search.json` is what
its search looks through.

What is ported, and where a component does less than the original, is in
[docs/catalog.md](docs/catalog.md).

## License

Apache-2.0. Code that you add to your app is yours to change under the same
terms. Files in a group are under the licence at their end,
and icons under the one at the start of their file.
