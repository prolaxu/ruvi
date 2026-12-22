//! `v-model` boxes: text fields.

use super::*;

impl<'a, 'input> Ctx<'a, 'input> {
    /// `v-model="store.field"` (with `@submit`, `@change`, `maxlength` and
    /// `autofocus`): makes the box a text field editing that `String` field.
    /// Returns its index in `inputs`.
    pub(super) fn input(
        &mut self,
        node: XNode,
        id: Option<&str>,
        clicks: bool,
    ) -> Result<Option<usize>, Error> {
        let Some(path) = self.raw(node, "v-model") else {
            for a in [
                "@submit",
                "@change",
                "maxlength",
                "autofocus",
                "multiline",
                "caret",
            ] {
                if self.has(node, a) {
                    return Err(self.err(
                        node,
                        format!("{a} only applies to a box with v-model=\"...\""),
                    ));
                }
            }
            return Ok(None);
        };
        if self.alias.is_some() {
            return Err(self.err(node, "v-model can't be used inside v-for yet"));
        }
        if self.cur_input.is_some() {
            return Err(self.err(node, "a box with v-model can't contain another one"));
        }
        if clicks {
            return Err(self.err(
                node,
                "a box with v-model can't also have @click; clicking it focuses it",
            ));
        }
        let path = self.local(path.trim());
        let scope = Scope { cx: self };
        let var = match scope.path(&path) {
            Ok((Sym::Var(v), _)) if self.vars[v].editable => v,
            Ok((Sym::Var(v), VarType::String)) => {
                return Err(self.err(
                    node,
                    format!(
                        "v-model needs a String field; '{path}' is {} in Rust",
                        if self.vars[v].access == Access::Text {
                            "&str or Cow"
                        } else {
                            "not a String"
                        }
                    ),
                ))
            }
            Ok((_, ty)) if ty != VarType::String => {
                return Err(self.err(
                    node,
                    format!("v-model needs a String field; '{path}' is a {}", ty.name()),
                ))
            }
            Ok(_) => {
                return Err(self.err(
                    node,
                    format!("v-model needs a pub String field, not a getter: '{path}'"),
                ))
            }
            Err(e) => return Err(self.err(node, format!("v-model: {e}"))),
        };
        let id = id.map_or_else(|| format!("input.{path}"), str::to_string);
        if self.inputs.iter().any(|i| i.path == path) {
            return Err(self.err(node, format!("'{path}' already has a v-model box")));
        }
        let submit = match self.raw(node, "@submit") {
            Some(a) => Some(self.event(node, "@submit", &a)?),
            None => None,
        };
        let change = match self.raw(node, "@change") {
            Some(a) => Some(self.event(node, "@change", &a)?),
            None => None,
        };
        let max = match self.attr_number(node, "maxlength")? {
            Some(n) if n >= 1.0 && n.fract() == 0.0 => n as usize,
            Some(_) => return Err(self.err(node, "maxlength must be a whole number of at least 1")),
            None => 0,
        };
        let multiline = match self.raw(node, "multiline").as_deref() {
            None | Some("false") => false,
            Some("" | "true") => true,
            Some(v) => {
                return Err(self.err(
                    node,
                    format!("multiline takes no value (or true/false), not '{v}'"),
                ))
            }
        };
        let caret = match self.raw(node, "caret") {
            None => None,
            Some(c) => {
                let c = self.local(c.trim());
                let field = c.split_once('.').filter(|(s, f)| {
                    self.stores.iter().any(|x| x.name == *s && x.rows.is_none()) && valid_name(f)
                });
                if field.is_none() {
                    return Err(self.err(
                        node,
                        format!("caret is a store's rui::Sel field, like store.caret, not '{c}'"),
                    ));
                }
                Some(c)
            }
        };
        let k = self.inputs.len();
        match self.raw(node, "autofocus").as_deref() {
            None | Some("false") => {}
            Some("" | "true") => {
                if self.autofocus.is_some() {
                    return Err(self.err(node, "only one box can have autofocus"));
                }
                self.autofocus = Some(k);
            }
            Some(v) => {
                return Err(self.err(
                    node,
                    format!("autofocus takes no value (or true/false), not '{v}'"),
                ))
            }
        }
        self.inputs.push(Input {
            var,
            path,
            id,
            max,
            submit,
            change,
            multiline,
            caret,
            label: None,
        });
        Ok(Some(k))
    }
}
