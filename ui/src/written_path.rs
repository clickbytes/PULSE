//! How the window writes a path of this computer. A checkout can lie in any folder, so a picture of
//! a whole path would differ between two checkouts of the same commit. Only the tests that draw
//! pictures call `write_paths_from`, with the folder of their checkout, so that a picture is the
//! same wherever the checkout lies. Without that call the window writes the whole path.

use eframe::egui;
use std::path::{Path, MAIN_SEPARATOR};
use std::sync::Arc;

/// The folder that written paths leave out. It lives in the egui context, so it reaches every
/// place that draws without being passed down to it.
#[derive(Clone)]
struct WrittenRoot(Arc<Path>);

/// Makes this window write paths under `root` without the part that names `root`, because that part
/// differs between checkouts and would change a picture. Only the picture tests call this.
pub fn write_paths_from(ctx: &egui::Context, root: &Path) {
    ctx.data_mut(|data| data.insert_temp(egui::Id::NULL, WrittenRoot(root.into())));
}

/// The text the window shows for `path`. A path inside the folder given to `write_paths_from`
/// starts with "…" instead of that folder, so that pictures do not depend on where the checkout
/// lies. Every other path is written whole, because a person needs all of it to find the folder.
pub(crate) fn written_path(ctx: &egui::Context, path: &Path) -> String {
    let root = ctx.data(|data| data.get_temp::<WrittenRoot>(egui::Id::NULL));
    match root
        .as_ref()
        .and_then(|root| path.strip_prefix(&root.0).ok())
    {
        Some(rest) if !rest.as_os_str().is_empty() => {
            format!("…{MAIN_SEPARATOR}{}", rest.display())
        }
        _ => path.display().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A relative folder is enough: only the parts of the paths are compared, on every system.
    fn root() -> &'static Path {
        Path::new("checkout")
    }

    #[test]
    fn a_path_below_the_root_is_written_from_an_ellipsis() {
        let ctx = egui::Context::default();
        write_paths_from(&ctx, root());
        let path = root().join("fixtures").join("seed");
        assert_eq!(
            written_path(&ctx, &path),
            format!("…{MAIN_SEPARATOR}fixtures{MAIN_SEPARATOR}seed")
        );
    }

    #[test]
    fn a_path_outside_the_root_is_written_whole() {
        let ctx = egui::Context::default();
        write_paths_from(&ctx, root());
        let path = Path::new("elsewhere").join("fixtures").join("seed");
        assert_eq!(written_path(&ctx, &path), path.display().to_string());
    }

    #[test]
    fn without_a_root_the_whole_path_is_written() {
        let ctx = egui::Context::default();
        let path = root().join("fixtures").join("seed");
        assert_eq!(written_path(&ctx, &path), path.display().to_string());
    }

    #[test]
    fn the_root_itself_is_written_whole() {
        let ctx = egui::Context::default();
        write_paths_from(&ctx, root());
        assert_eq!(written_path(&ctx, root()), root().display().to_string());
    }
}
