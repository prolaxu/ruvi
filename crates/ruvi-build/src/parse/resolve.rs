//! Names in expressions: store fields, getters, list items and indexes, `$event`.

use super::*;

/// Resolves names in an expression from where it is written.
pub(super) struct Scope<'c, 'a, 'input> {
    pub(super) cx: &'c Ctx<'a, 'input>,
}

pub(super) fn var_type(t: &RustTy) -> Option<(VarType, Access)> {
    Some(match t {
        RustTy::Num { exact: true } => (VarType::F32, Access::Plain),
        RustTy::Num { exact: false } => (VarType::F32, Access::Num),
        RustTy::Bool => (VarType::Bool, Access::Plain),
        RustTy::Text { .. } => (VarType::String, Access::Text),
        RustTy::Color => (VarType::Color, Access::Plain),
        RustTy::List(_) | RustTy::Named(_) | RustTy::Ref(_) | RustTy::Option(_) | RustTy::Other => {
            return None
        }
    })
}

impl Resolve for Scope<'_, '_, '_> {
    fn token(&self, name: &str) -> Result<[f32; 4], String> {
        self.cx.token_color(name).ok_or_else(|| match name {
            "slots" if self.cx.frames.is_empty() => {
                "$slots only works inside a component".to_string()
            }
            "slots" => "write which slot: $slots.header is true when it is given".to_string(),
            _ => format!("undefined color token '${name}'"),
        })
    }

    fn palette(&self) -> &Palette {
        &self.cx.palette
    }

    fn lacks(&self, path: &str) -> bool {
        let Some((head, member)) = path.split_once('.') else {
            return false;
        };
        let Some((a, RowName::Item)) = self.cx.row_named(head) else {
            return false;
        };
        let l = &self.cx.lists[a.list];
        !l.members.iter().any(|m| m.name == member) && !l.subs.iter().any(|s| s.0 == member)
    }

    fn row(&self, name: &str) -> Result<(Sym, Vec<Member>), String> {
        match self.cx.row_named(name) {
            Some((a, RowName::Item)) => {
                Ok((Sym::Row(a.list), self.cx.lists[a.list].members.clone()))
            }
            _ => Err(format!("'{name}' is not the item of a v-for")),
        }
    }

    fn list(&self, path: &str) -> Result<(Sym, Vec<Member>), String> {
        let cx = self.cx;
        if let Some((head, field)) = path.split_once('.') {
            if let Some((a, RowName::Item)) = cx.row_named(head) {
                let mut subs = cx.lists[a.list].subs.iter();
                if let Some((_, item, _)) = subs.find(|s| s.0 == field) {
                    let sym = Sym::Item {
                        list: a.list,
                        field: field.into(),
                        ty: VarType::F32,
                        access: Access::Plain,
                        call: false,
                    };
                    return Ok((sym, cx.members_of(item)));
                }
            }
        }
        let full = cx.local(path);
        let at = cx.split_store(&full);
        match at.and_then(|(s, name)| cx.store_list(s, name)) {
            Some(l) => Ok((Sym::List(l), cx.lists[l].members.clone())),
            None => Err(format!("'{path}' is no list; write one like page.todos")),
        }
    }

    fn path(&self, path: &str) -> Result<(Sym, VarType), String> {
        let cx = self.cx;
        if let Some(axis) = path.strip_prefix("$event") {
            let payload = cx.payload.borrow();
            if !payload.is_empty() {
                return cx.event_value(&payload, axis);
            }
            let Some(told) = cx.told.get() else {
                return Err("$event only works in the handler of a component's event that carries a value, like Picked(i32), and in @drag, @scroll, @resize, @visible, @wheel, @pan, @swipe, @drop-files and @drag-files: $event.y in @scroll=\"...\"".into());
            };
            return told.field(axis);
        }
        let parts: Vec<&str> = path.split('.').collect();
        if path == "focused" {
            return match cx.cur_input {
                Some(k) => Ok((Sym::Focused(k), VarType::Bool)),
                None => Err("'focused' can only be used inside a box with v-model".into()),
            };
        }
        if let Some((a, named)) = cx.row_named(parts[0]) {
            if named == RowName::Index {
                return match parts[..] {
                    [_] => Ok((Sym::Index(a.list), VarType::F32)),
                    _ => Err(format!("'{path}': {} is a row's index, a number", parts[0])),
                };
            }
            let l = &cx.lists[a.list];
            // `g.tasks.len`: how many items a nested list has.
            let member = path[parts[0].len()..].trim_start_matches('.');
            if let Some(sub) = member.strip_suffix(".len") {
                if l.subs.iter().any(|x| x.0 == sub) {
                    return Ok((
                        Sym::Item {
                            list: a.list,
                            field: format!("{sub}.len"),
                            ty: VarType::F32,
                            access: Access::Num,
                            call: true,
                        },
                        VarType::F32,
                    ));
                }
            }
            if member.is_empty() {
                let names: Vec<&str> = l.members.iter().map(|m| m.name.as_str()).collect();
                return Err(format!(
                    "'{path}' is an item; use one of its fields: {}",
                    names.join(", ")
                ));
            }
            let m = l.members.iter().find(|m| m.name == member).ok_or_else(|| {
                    let names: Vec<&str> = l.members.iter().map(|m| m.name.as_str()).collect();
                    let subs = if l.subs.iter().any(|x| x.0 == member) {
                        format!("; '{member}' is a list: repeat it with v-for=\"x in {path}\", or count it with {path}.len")
                    } else {
                        String::new()
                    };
                    format!(
                        "'{}' items have no field or getter '{member}'; they have: {}{subs}",
                        l.name,
                        names.join(", ")
                    )
                })?;
            return Ok((
                Sym::Item {
                    list: a.list,
                    field: m.name.clone(),
                    ty: m.ty,
                    access: m.access,
                    call: m.call,
                },
                m.ty,
            ));
        }
        let full = cx.local(path);
        let path = full.as_str();
        let Some((s, rest)) = cx.split_store(path) else {
            let names: Vec<&str> = cx.stores.iter().map(|s| s.name.as_str()).collect();
            return Err(if names.is_empty() {
                format!("undefined name '{path}'; there are no stores (#[derive(ruvi::Store)] in an <rscript>)")
            } else {
                format!(
                    "undefined name '{path}'; the stores are: {}",
                    names.join(", ")
                )
            });
        };
        let store = &cx.stores[s];
        let parts: Vec<&str> = rest.split('.').filter(|p| !p.is_empty()).collect();
        match parts[..] {
            [] => Err(format!(
                "'{path}' is a store; use one of its fields, like {path}.<name>"
            )),
            [name] => {
                if let Some(i) = cx.vars.iter().position(|v| v.store == s && v.name == name) {
                    return Ok((Sym::Var(i), cx.vars[i].ty));
                }
                if let Some(g) = cx
                    .getters
                    .iter()
                    .position(|g| g.store == s && g.name == name)
                {
                    return Ok((Sym::Getter(g), cx.getters[g].ty));
                }
                if cx.store_list(s, name).is_some() {
                    return Err(format!(
                        "'{path}' is a list; repeat over it with v-for=\"x in {path}\" or count it with {path}.len"
                    ));
                }
                Err(cx.no_member(s, name, &store.ty))
            }
            [name, "len"] => match cx.store_list(s, name) {
                Some(l) => Ok((Sym::ListLen(l), VarType::F32)),
                None => Err(format!("store '{}' has no list '{name}'", store.name)),
            },
            // Not a store in this one.
            [name, ..] if cx.store_list(s, name).is_none() && !cx.is_var(s, name) => {
                Err(cx.no_member(s, name, &store.ty))
            }
            _ => Err(format!(
                "'{path}': write store.field, store.getter or store.list.len"
            )),
        }
    }
}

impl Ctx<'_, '_> {
    /// `$event` in the handler of an event with these values: `axis` is what
    /// follows it, like `.name`, or `.1` when there are several.
    fn event_value(&self, values: &[Payload], axis: &str) -> Result<(Sym, VarType), String> {
        let (p, before, field) = self.event_part(values, axis)?;
        let item = match (&p.ty, field) {
            (ValTy::Is(ty), "") => return Ok((Sym::Payload(p.n, *ty), *ty)),
            (ValTy::Is(ty), _) => {
                return Err(format!(
                    "$event{axis}: this event's value is a {}; write just $event{before}",
                    ty.name()
                ))
            }
            (ValTy::Item(item) | ValTy::ItemRef(item), _) => item,
            (ValTy::List(_) | ValTy::Code(_), _) => unreachable!("only a v-watch has these"),
        };
        let members = self.members_of(item);
        let have = || {
            let names: Vec<&str> = members.iter().map(|m| m.name.as_str()).collect();
            names.join(", ")
        };
        let Some(m) = members.iter().find(|m| m.name == field) else {
            return Err(match field {
                "" => format!(
                    "$event{before} is a {item}; use one of its fields: {}",
                    have()
                ),
                _ => format!("$event{axis}: {item} has no '{field}'; it has: {}", have()),
            });
        };
        let sym = Sym::PayloadField {
            n: p.n,
            field: m.name.clone(),
            access: m.access,
            call: m.call,
        };
        Ok((sym, m.ty))
    }

    /// Which of an event's values `$event<axis>` names: the value, how it is
    /// written after `$event`, and what field of it follows.
    pub(super) fn event_part<'v, 's>(
        &self,
        values: &'v [Payload],
        axis: &'s str,
    ) -> Result<(&'v Payload, &'s str, &'s str), String> {
        let after = |s: &'s str| s.strip_prefix('.').unwrap_or("");
        if let [p] = values {
            return Ok((p, "", after(axis)));
        }
        let first = after(axis).split('.').next().unwrap_or("");
        match first.parse::<usize>().ok().and_then(|k| values.get(k)) {
            Some(p) => {
                let (before, field) = axis.split_at(first.len() + 1);
                Ok((p, before, after(field)))
            }
            None => {
                let each: Vec<String> = values
                    .iter()
                    .enumerate()
                    .map(|(k, p)| format!("$event.{k} (a {})", p.ty.name()))
                    .collect();
                Err(format!(
                    "$event{axis}: this event carries {} values: {}",
                    values.len(),
                    each.join(", ")
                ))
            }
        }
    }

    /// What the items called `name` offer, if a script has that struct.
    pub(super) fn members_of(&self, name: &str) -> Vec<Member> {
        let mut all = self.structs.iter();
        all.find(|x| x.name == name)
            .map_or(Vec::new(), |it| self.item_members(it))
    }

    /// Whether store `s` has a field or getter `name`.
    fn is_var(&self, s: usize, name: &str) -> bool {
        let mut vars = self.vars.iter();
        let mut getters = self.getters.iter();
        vars.any(|v| v.store == s && v.name == name)
            || getters.any(|g| g.store == s && g.name == name)
    }
}
