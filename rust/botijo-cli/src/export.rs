use std::{
    fs,
    io::{self, IsTerminal, Write},
};

use botijo::{Drawing, Painter, record, render};

use crate::args::Export;

fn save(export: &Export, content: &[u8]) -> io::Result<()> {
    let Some(path) = &export.output else {
        let mut output = io::stdout().lock();

        output.write_all(content)?;
        return output.flush();
    };

    // The reason alone does not say which file it is about.
    fs::write(path, content)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))
}

pub(crate) fn svg(export: &Export) -> io::Result<()> {
    let draw = if export.is_animated { record } else { render };

    save(export, (draw(&export.bot) + "\n").as_bytes())
}

pub(crate) fn png(export: &Export) -> io::Result<()> {
    if export.output.is_none() && io::stdout().is_terminal() {
        let name = &export.bot.name;

        return Err(io::Error::other(format!(
            "a PNG file is no good on the screen. Save it with -o {name}.png"
        )));
    }

    let mut painter = Painter::new();
    let picture = painter.paint(&Drawing::still(&export.bot), export.bot.size as u32);

    save(export, &picture.png())
}
