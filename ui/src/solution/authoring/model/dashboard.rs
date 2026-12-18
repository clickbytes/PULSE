//! Staged portable dashboard selections and order.
use super::{Error, Manifest, Model, Result};
use pulse::solution::Widget;

pub(in crate::solution::authoring) struct Dashboard {
    widgets: Vec<Widget>,
}

impl Dashboard {
    pub(in crate::solution::authoring) fn new(manifest: &Manifest) -> Self {
        Self {
            widgets: manifest.widgets.clone(),
        }
    }

    pub(in crate::solution::authoring) fn is_default(&self) -> bool {
        self.widgets.is_empty()
    }

    pub(in crate::solution::authoring) fn ordered(&self) -> &[Widget] {
        if self.is_default() {
            &Widget::ALL
        } else {
            &self.widgets
        }
    }

    pub(in crate::solution::authoring) fn set_visible(
        &mut self,
        widget: Widget,
        visible: bool,
    ) -> Result<()> {
        let current = self.ordered().iter().position(|&item| item == widget);
        match (current, visible) {
            (None, true) => self.widgets.push(widget),
            (Some(_), false) if self.ordered().len() == 1 => {
                return Err(Error("keep at least one portable dashboard widget".into()));
            }
            (Some(index), false) => {
                self.make_explicit();
                self.widgets.remove(index);
            }
            _ => {}
        }
        Ok(())
    }

    pub(in crate::solution::authoring) fn move_by(
        &mut self,
        widget: Widget,
        delta: isize,
    ) -> Result<()> {
        if !matches!(delta, -1 | 1) {
            return Err(Error(
                "move a dashboard widget one position at a time".into(),
            ));
        }
        let index = self
            .ordered()
            .iter()
            .position(|&item| item == widget)
            .ok_or_else(|| Error("choose a visible dashboard widget".into()))?;
        let destination = index
            .checked_add_signed(delta)
            .filter(|&position| position < self.ordered().len())
            .ok_or_else(|| Error("dashboard widget is already at that boundary".into()))?;
        self.make_explicit();
        self.widgets.swap(index, destination);
        Ok(())
    }

    pub(in crate::solution::authoring) fn reset(&mut self) {
        self.widgets.clear();
    }

    fn make_explicit(&mut self) {
        if self.is_default() {
            self.widgets.extend(Widget::ALL);
        }
    }
}

impl Model {
    pub(in crate::solution::authoring) fn apply_dashboard(
        &mut self,
        dashboard: &Dashboard,
    ) -> Result<bool> {
        if self.manifest.widgets == dashboard.widgets {
            return Ok(false);
        }
        self.edit(|manifest| {
            manifest.widgets.clone_from(&dashboard.widgets);
            Ok(())
        })?;
        Ok(true)
    }
}
