// Copyright (C) 2026 ItsAlphaNeon
// Copyright (C) 2026 ravenmarkdev-alt
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Browser behaviour: tabs, tree open/close, selection, scrolling and drag and drop into the project, and the menu
//! bar's ways in.
// spec: ui/browser.md, ui/browser-commands.md

use os_model::{ChannelKind, ClipSource};
use os_ui::Rect;

use crate::app::{Action, App, Drag, Win};
use crate::playlist::{Cmd, Mark, PItem, Popup};
use crate::playlist::{self as pl, PickKind};
use crate::views::browser::{self as view, Item};

/// Mouse travel before a press on an item becomes a drag (spec §3).
const DRAG_START: f32 = 4.0;
/// How long a clicked sample plays (spec §7).
const PREVIEW_LIMIT: std::time::Duration = std::time::Duration::from_secs(5);

impl App {
    /// Browser actions; returns whether `a` was one.
    pub(crate) fn browser_act(&mut self, a: &Action) -> bool {
        if *a == Action::BrowserSplitter {
            self.browser_split_press();
            return true;
        }
        let s = &mut self.state;
        match *a {
            Action::BrowserTab(i) => {
                self.browser_click = None;
                s.browser_tab = i;
                s.browser_scroll = 0.0;
            }
            Action::BrowserCollapse => {
                let tab = format!("{}:", s.browser_tab);
                s.browser_open.retain(|k| !k.starts_with(&tab));
                s.browser_scroll = 0.0;
            }
            Action::BrowserReread => reread(s),
            Action::BrowserList => {}
            Action::BrowserMenu => {
                let (x, y) = view::menu_at(s);
                let open = s.playlist.popup.as_ref().is_some_and(|p| p.x == x && p.y == y);
                s.playlist.popup = if open { None } else { Some(Popup { x, y, items: options_menu(s), sub: None, scroll: [0; 2] }) };
            }
            Action::BrowserSearch => s.browser_search_focus = true,
            Action::BrowserPlugFilter(i) => {
                s.browser_plug_filter = i;
                s.browser_plug_cat = None;
                s.browser_scroll = 0.0;
            }
            Action::BrowserPlugCat(c) => {
                s.browser_plug_cat = c;
                s.browser_scroll = 0.0;
            }
            Action::BrowserPlugStar(i) => {
                let Some(f) = crate::views::plugin_panel::list(s).into_iter().nth(i) else { return true };
                crate::plugin_menu::run(self, crate::plugin_menu::PlugCmd::Star { effect: f.effect, index: f.entry().index });
            }
            Action::BrowserRow(i) => {
                let Some(row) = view::rows(s).into_iter().nth(i) else { return true };
                let project = project_path(&row.item);
                let now = std::time::Instant::now();
                // On a phone, a single tap must open a project. Requiring a second tap is awkward on touchscreens.
                let double = cfg!(target_os = "android") || project.as_ref().is_some_and(|path| {
                    self.browser_click.as_ref().is_some_and(|(last, time)| last == path && now.duration_since(*time).as_millis() < 400)
                });
                self.browser_click = if double { None } else { project.map(|path| (path, now)) };
                select(s, &row.key);
                // The plugin browser: one tap adds the selected plugin on Android; desktop keeps double-click behaviour.
                if s.browser_tab == view::PLUGIN_TAB {
                    let now = std::time::Instant::now();
                    let double = cfg!(target_os = "android") || s.browser_plug_click.as_ref().is_some_and(|(k, t)| *k == row.key && now.duration_since(*t).as_millis() < 400);
                    s.browser_plug_click = if double { None } else { Some((row.key.clone(), now)) };
                    if double {
                        let m = match row.item {
                            Item::Generator(i) => crate::plugin_menu::add_generator(self, i, None),
                            Item::Effect(i) => crate::plugin_menu::add_effect(self, i, None),
                            _ => None,
                        };
                        if m.is_some() {
                            self.state.message = m;
                        }
                        self.invalidate();
                        return true;
                    }
                }
                if row.open.is_some() && !s.browser_open.remove(&row.key) {
                    s.browser_open.insert(row.key.clone());
                }
                match row.item {
                    Item::Pattern(n) => {
                        s.pattern = n;
                    }
                    Item::Channel(c) => {
                        s.selected_channel = c;
                        s.rack.select_only(c);
                    }
                    Item::History(e) => s.message = crate::history::go_to(s, e),
                    // The Freesound search row gives the browser's search field to the query (crate::freesound).
                    Item::FreesoundSearch => {
                        s.freesound.typing = true;
                        s.browser_search_focus = true;
                    }
                    Item::Freesound(i) => crate::freesound::preview(self, i),
                    _ => {}
                }
                if double && project.is_some() {
                    self.drop_file(project.unwrap());
                    return true;
                }
                if let Item::Sample(path) = &row.item {
                    self.preview_sample(path);
                }
                let s = &mut self.state;
                s.browser_scroll = s.browser_scroll.min(view::max_scroll(s));
                if !matches!(row.item, Item::None | Item::File(_) | Item::History(_) | Item::FreesoundSearch | Item::Freesound(_)) {
                    self.drag = Some(Drag::Browser { item: row.item, label: row.label, m0: self.mouse, started: false });
                }
            }
            _ => return false,
        }
        self.invalidate();
        true
    }

    /// Clicking a sample plays it once (spec §7): cut off after `PREVIEW_LIMIT` unless "Full sample preview" is ticked.
    pub(crate) fn preview_sample(&self, path: &str) {
        let mut p = crate::app::preview_project(path);
        p.tempo = Some(self.state.tempo);
        crate::preview_track::route(&mut p, &self.state.project, crate::prefs::number(&crate::prefs::BROWSER_PREVIEW_TRACK));
        let limit = (!view::opt(&self.state, view::OPT_PREVIEW)).then_some(PREVIEW_LIMIT);
        self.transport.preview_for(p, limit);
    }

