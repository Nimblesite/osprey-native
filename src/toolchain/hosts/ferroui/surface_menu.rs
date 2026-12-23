//! The keyboard in a menu or a list a scene opens ([UI-MACHINE-A11Y], WCAG 2.1.1, 2.4.3): opening one with a key moves
//! the focus to its chosen item or its first, the arrows, Home and End walk it, and closing it gives the focus back.

use std::cell::RefCell;
use std::collections::HashSet;

use crate::cabi::{self, FerroHandle};
use crate::scene::{Access, Role};
use crate::surface_access::Placed;

/// A control of the current frame, in drawing order.
type Drawn = (FerroHandle, Placed);

/// What is open, as the keyboard sees it.
#[derive(Default)]
struct Menu {
    /// The last key pressed a control and no menu has opened since.
    asked: bool,
    /// The control whose press opened the menu that has the focus.
    opener: Option<Placed>,
    /// The items the last frame drew.
    items: HashSet<(i64, String)>,
}

thread_local! {
    static MENU: RefCell<Menu> = RefCell::default();
}

fn id(found: &Placed) -> (i64, String) {
    (found.ordinal, found.key.clone())
}

fn is_item(found: &Placed) -> bool {
    found.access.role == Role::MenuItem
}

/// A key pressed `found`: a menu that opens next is its.
pub fn pressed(found: &Placed) {
    MENU.with(|menu| {
        let mut menu = menu.borrow_mut();
        menu.asked = true;
        // An item that opens a further menu leaves the first opener to go back to.
        if !is_item(found) { menu.opener = Some(found.clone()) }
    });
}

/// Another key or text came: a menu that opens now is not the pressed control's, so it leaves the focus alone.
pub fn passed() {
    MENU.with(|menu| menu.borrow_mut().asked = false);
}

/// The pointer took over: a menu it opens leaves the focus where the pointer put it.
pub fn pointed() {
    MENU.with(|menu| {
        let mut menu = menu.borrow_mut();
        menu.asked = false;
        menu.opener = None;
    });
}

/// Moves the focus into a menu a key has just opened, or back to its opener once the item that had it is gone: the menu
/// closed, or typing narrowed its list. `before` had the focus in the last frame.
pub fn follow(drawn: &[Drawn], before: Option<&(i64, String)>) {
    let items: Vec<&Drawn> = drawn.iter().filter(|(_, found)| is_item(found)).collect();
    let now: HashSet<_> = items.iter().map(|(_, found)| id(found)).collect();
    let target = MENU.with(|menu| {
        let mut menu = menu.borrow_mut();
        let was = std::mem::replace(&mut menu.items, now.clone());
        let left = before.is_some_and(|one| was.contains(one) && !now.contains(one));
        let opened: Vec<&Drawn> = items.into_iter().filter(|(_, found)| !was.contains(&id(found))).collect();
        if menu.asked && !opened.is_empty() {
            menu.asked = false;
            return opened.iter().find(|(_, found)| found.access.selected).or(opened.first()).map(|(object, _)| *object);
        }
        let opener = menu.opener.clone().filter(|_| left);
        if now.is_empty() && left { menu.opener = None }
        opener.and_then(|opener| again(drawn, &opener))
    });
    if let Some(object) = target { cabi::focus(object) }
}

/// `opener` in the current frame: by its key, or where it stood when a choice has renamed it.
fn again(drawn: &[Drawn], opener: &Placed) -> Option<FerroHandle> {
    let same = |found: &Placed| found.ordinal == opener.ordinal && !is_item(found);
    let named = drawn.iter().find(|(_, found)| same(found) && found.key == opener.key);
    let there = || drawn.iter().rev().find(|(_, found)| same(found) && found.access.holds(opener.access.centre()));
    named.or_else(there).map(|(object, _)| *object)
}

/// The item the key `name` moves to from the item `object`, itself when it is the last that way; only items in its own
/// column, so a menu beside it is not entered. None when `object` is no item or `name` walks no menu.
pub fn beside(drawn: &[Drawn], object: FerroHandle, name: &str) -> Option<FerroHandle> {
    let (_, from) = drawn.iter().find(|(one, found)| *one == object && is_item(found))?;
    let column: Vec<_> = drawn
        .iter()
        .filter(|(_, found)| is_item(found) && found.ordinal == from.ordinal && level(&found.access, &from.access))
        .map(|(one, _)| *one)
        .collect();
    let at = column.iter().position(|one| *one == object)?;
    let next = match name {
        "down" => column.len().saturating_sub(1).min(at.saturating_add(1)),
        "up" => at.saturating_sub(1),
        "home" => 0,
        "end" => column.len().saturating_sub(1),
        _ => return None,
    };
    column.get(next).copied()
}

/// Whether two items share a column.
fn level(one: &Access, other: &Access) -> bool {
    one.x < other.x + other.w && other.x < one.x + one.w
}
