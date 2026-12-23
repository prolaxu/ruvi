//! A tree, kept as the list of its rows that show.

#[derive(ruvi::Store)]
pub struct Files {
    #[ruvi(max = 40)]
    #[ruvi(default = children("", 0))]
    pub shown: Vec<File>,
    #[ruvi(default = "src")]
    pub picked: String,
}

#[derive(ruvi::Item)]
pub struct File {
    pub name: String,
    pub level: i32,
    pub open: bool,
    pub leaf: bool,
}

/// What a folder holds. An app would read the disk here.
fn children(folder: &str, level: i32) -> Vec<File> {
    let names: &[&str] = match folder {
        "" => &["src", "ui", "Cargo.toml"],
        "src" => &["main.rs", "lib.rs"],
        "ui" => &["pages", "app.rui"],
        "pages" => &["home.rui", "about.rui"],
        _ => &[],
    };
    let file = |name: &&str| File {
        name: (*name).into(),
        level,
        open: false,
        leaf: name.contains('.'),
    };
    names.iter().map(file).collect()
}

impl Files {
    pub fn toggle(&mut self, i: usize) {
        let (level, open) = (self.shown[i].level, !self.shown[i].open);
        self.shown[i].open = open;
        if open {
            let inside = children(&self.shown[i].name, level + 1);
            self.shown.splice(i + 1..i + 1, inside);
        } else {
            let inside = self.shown[i + 1..].iter().take_while(|f| f.level > level).count();
            self.shown.drain(i + 1..i + 1 + inside);
        }
    }

    pub fn pick(&mut self, i: usize) {
        self.picked = self.shown[i].name.clone();
    }
}
