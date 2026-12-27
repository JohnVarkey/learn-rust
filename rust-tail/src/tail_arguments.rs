use std::{error::Error, path::PathBuf};

#[derive(Debug)]
pub struct TailArguments {
    path: PathBuf,
    should_follow: bool,
    lines_to_print: usize,
}

impl TailArguments {
    pub fn from_args(args: &[String]) -> Result<TailArguments, Box<dyn Error>> {
        let mut should_follow = false;
        let mut lines_to_print = 10;
        let mut path: Option<PathBuf> = None;

        let mut iter = args.iter();
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "-f" => should_follow = true,
                "-n" => {
                    let Some(value) = iter.next() else {
                        return Err("Empty Flag: -n".into());
                    };
                    lines_to_print = value.trim().parse::<usize>()?;
                }
                _ => path = Some(PathBuf::from(arg.clone())),
            }
        }

        let path = path.ok_or("usage: rust-tail [-f] [-n <lines>] <path>")?;
        Ok(Self {
            path,
            should_follow,
            lines_to_print,
        })
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    pub fn should_follow(&self) -> bool {
        self.should_follow
    }

    pub fn lines_to_print(&self) -> usize {
        self.lines_to_print
    }
}
