//! Arayüz. Yalnızca gösterir ve ayar gönderir; tuş kararlarına karışmaz.

use crate::config::{Config, Scope};
use crate::engine::{Key, Mode, Pair};
use crate::hook::{Cmd, Event, Handle, PairState};
use crate::{icon, win};
use eframe::egui::{self, *};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

// Klavye kasası grisi, tuş beyazı ve çiftin iki yanı için iki renk.
const CASE: Color32 = Color32::from_rgb(0xD5, 0xDC, 0xE1);
const PLATE: Color32 = Color32::from_rgb(0xE6, 0xEB, 0xEE);
const CAP: Color32 = Color32::from_rgb(0xFB, 0xFC, 0xFD);
const EDGE: Color32 = Color32::from_rgb(0xA9, 0xB5, 0xBE);
const INK: Color32 = Color32::from_rgb(0x1B, 0x28, 0x33);
const MUTED: Color32 = Color32::from_rgb(0x50, 0x5F, 0x6B);
const SIDE: [Color32; 2] =
    [Color32::from_rgb(0x24, 0x55, 0xC9), Color32::from_rgb(0x9C, 0x2C, 0x6B)];
const WARN: Color32 = Color32::from_rgb(0x9A, 0x3B, 0x12);

const TRACE: Duration = Duration::from_secs(4);

pub struct Start {
    pub config: Config,
    pub path: PathBuf,
    pub error: Option<String>,
    pub handle: Handle,
    pub events: Receiver<Event>,
    pub hidden: bool,
}

struct App {
    config: Config,
    path: PathBuf,
    handle: Handle,
    events: Receiver<Event>,
    quit: Arc<AtomicBool>,
    start_hidden: bool,
    tray: Option<TrayIcon>,
    /// Her çift için son saniyelerin durum değişimleri.
    trace: VecDeque<(Instant, Vec<PairState>)>,
    capture: Option<(usize, usize)>,
    exe: Option<String>,
    own: bool,
    /// Yönetici yetkisiyle çalıştığı için ulaşamadığımız son program.
    needs_admin: Option<String>,
    autostart: bool,
    programs: Vec<String>,
    notice: Option<String>,
}

fn mode_text(mode: Mode, p: &Pair) -> String {
    match mode {
        Mode::LastWins => "Son basılan kazanır".into(),
        Mode::FirstWins => "İlk basılan kazanır".into(),
        Mode::Neutral => "İkisi birden basılıysa dur".into(),
        Mode::PreferA => format!("Hep {} kazanır", win::key_name(p.a)),
        Mode::PreferB => format!("Hep {} kazanır", win::key_name(p.b)),
    }
}

pub fn run(s: Start) -> eframe::Result {
    let viewport = ViewportBuilder::default()
        .with_title(win::TITLE)
        .with_inner_size([600.0, 740.0])
        .with_min_inner_size([480.0, 420.0])
        .with_active(!s.hidden)
        .with_icon(IconData { rgba: icon::rgba(64, true), width: 64, height: 64 });
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(win::TITLE, options, Box::new(|cc| Ok(Box::new(App::new(cc, s)))))
}

fn tray_icon(on: bool) -> Icon {
    Icon::from_rgba(icon::rgba(32, on), 32, 32).expect("geçerli simge")
}

fn style(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    // Bahnschrift (DIN) Windows ile gelir ve tuş üstü yazılarına benzer.
    if let Ok(data) = std::fs::read(r"C:\Windows\Fonts\bahnschrift.ttf") {
        // DIN'in satır kutusu üstten dar; yazı düğmede ortalansın.
        let tweak = FontTweak { y_offset_factor: 0.09, ..Default::default() };
        fonts.font_data.insert("din".into(), Arc::new(FontData::from_owned(data).tweak(tweak)));
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "din".into());
    }
    ctx.set_fonts(fonts);
    ctx.set_theme(Theme::Light);
    ctx.all_styles_mut(|s| {
        for (t, size) in
            [(TextStyle::Body, 15.0), (TextStyle::Button, 15.0), (TextStyle::Heading, 19.0)]
        {
            s.text_styles.insert(t, FontId::proportional(size));
        }
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.button_padding = vec2(10.0, 5.0);
        s.spacing.interact_size.y = 28.0;
        let v = &mut s.visuals;
        v.override_text_color = Some(INK);
        v.panel_fill = CASE;
        v.window_fill = CAP;
        v.extreme_bg_color = CAP;
        v.selection.bg_fill = SIDE[0].gamma_multiply(0.25);
        v.selection.stroke = Stroke::new(2.0, SIDE[0]);
        let w = &mut v.widgets;
        for (x, fill, line) in [
            (&mut w.inactive, CAP, EDGE),
            (&mut w.hovered, Color32::WHITE, MUTED),
            (&mut w.active, PLATE, INK),
            (&mut w.open, CAP, MUTED),
        ] {
            x.weak_bg_fill = fill;
            x.bg_fill = fill;
            x.bg_stroke = Stroke::new(1.0, line);
            x.corner_radius = CornerRadius::same(4);
            x.expansion = 0.0;
        }
    });
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, s: Start) -> Self {
        style(&cc.egui_ctx);
        win::drop_raw_keyboard();

        // Kanca olaylarını arayüze taşıyan aracı: kanca hiçbir zaman beklemez.
        let (tx, events) = channel();
        let ctx = cc.egui_ctx.clone();
        let from_hook = s.events;
        std::thread::spawn(move || {
            for e in from_hook {
                if tx.send(e).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        });

        let quit = Arc::new(AtomicBool::new(false));
        let menu = Menu::new();
        let show = MenuItem::new("Pencereyi göster", true, None);
        let toggle = MenuItem::new("Aç / kapat (Ctrl+Alt+F8)", true, None);
        let exit = MenuItem::new("Çık", true, None);
        let _ = menu.append_items(&[&show, &toggle, &exit]);
        let (show, toggle, exit) = (show.id().clone(), toggle.id().clone(), exit.id().clone());

        let reveal = |ctx: &Context| {
            win::show_window();
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            ctx.request_repaint();
        };
        let ctx = cc.egui_ctx.clone();
        win::on_show_request(move || reveal(&ctx));
        let (ctx, handle, q) = (cc.egui_ctx.clone(), s.handle.clone(), quit.clone());
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
            if e.id == show {
                reveal(&ctx);
            } else if e.id == toggle {
                handle.send(Cmd::Toggle);
            } else if e.id == exit {
                q.store(true, Ordering::Relaxed);
                ctx.request_repaint();
            }
        })));
        let ctx = cc.egui_ctx.clone();
        TrayIconEvent::set_event_handler(Some(move |e| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = e
            {
                reveal(&ctx);
            }
        }));
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip(win::TITLE)
            .with_icon(tray_icon(s.config.enabled))
            .build()
            .ok();

        App {
            notice: s.error.map(|e| {
                format!(
                    "easypeek.toml okunamadı ({e}). Varsayılan ayarlar kullanılıyor; \
                         bir ayarı değiştirirsen dosyanın üzerine yazılır."
                )
            }),
            config: s.config,
            path: s.path,
            handle: s.handle,
            events,
            quit,
            start_hidden: s.hidden,
            tray,
            trace: VecDeque::new(),
            capture: None,
            exe: None,
            own: false,
            needs_admin: None,
            autostart: win::autostart(),
            programs: vec![],
        }
    }

    fn save(&mut self) {
        if let Err(e) = self.config.save(&self.path) {
            self.notice = Some(format!(
                "Ayarlar kaydedilemedi: {e} EasyPeek'i yazma iznin olan bir klasöre taşı."
            ));
        }
    }

    fn sync_tray(&self) {
        if let Some(t) = &self.tray {
            let on = self.config.enabled;
            let _ = t.set_icon(Some(tray_icon(on)));
            let _ = t.set_tooltip(Some(if on { "EasyPeek açık" } else { "EasyPeek kapalı" }));
        }
    }

    fn on_event(&mut self, e: Event) {
        match e {
            Event::State(at, states) => self.trace.push_back((at, states)),
            Event::Captured(key) => {
                if let Some((pair, side)) = self.capture.take() {
                    if self.config.set_key(pair, side, key) {
                        self.trace.clear();
                        self.save();
                        self.handle.send(Cmd::Config(self.config.clone()));
                    } else {
                        self.notice = Some(format!(
                            "{} zaten kullanılıyor. Başka bir tuş seç.",
                            win::key_name(key)
                        ));
                    }
                }
            }
            Event::CaptureCancelled => self.capture = None,
            Event::Foreground { exe, own, needs_admin } => {
                let blocked = needs_admin && self.config.runs_in(exe.as_deref());
                self.own = own;
                // Kendi penceremize dönünce son oyunun uyarısı görünmeye devam etsin.
                if !own {
                    self.needs_admin = exe.clone().filter(|_| blocked);
                }
                self.exe = exe;
            }
            Event::Enabled(on) => {
                self.config.enabled = on;
                self.save();
                self.sync_tray();
            }
            Event::InjectionBlocked => {
                self.notice = Some(
                    "Öndeki program tuş gönderimini engelledi, tuşların normal çalışıyor. \
                     Bu genelde hile korumasıdır; EasyPeek o oyunda kullanılamaz."
                        .into(),
                )
            }
            Event::HotkeyTaken => {
                self.notice = Some(
                    "Ctrl+Alt+F8 başka bir programda. Açıp kapatmak için pencereyi kullan.".into(),
                )
            }
            Event::HookFailed => {
                self.notice = Some("Klavye dinlenemiyor. EasyPeek'i kapatıp yeniden aç.".into())
            }
        }
    }

    fn header(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let on = self.config.enabled;
            let (rect, r) = ui.allocate_exact_size(vec2(92.0, 44.0), Sense::click());
            r.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, on, "EasyPeek"));
            let p = ui.painter();
            let line = if r.has_focus() || r.hovered() { INK } else { EDGE };
            p.rect(
                rect,
                8,
                if on { SIDE[0] } else { PLATE },
                Stroke::new(1.5, line),
                StrokeKind::Inside,
            );
            let t = ui.ctx().animate_bool(r.id, on);
            let x = egui::lerp(rect.left() + 4.0..=rect.right() - 40.0, t);
            let knob = Rect::from_min_size(pos2(x, rect.top() + 4.0), vec2(36.0, 36.0));
            p.rect(knob, 6, CAP, Stroke::new(1.0, EDGE), StrokeKind::Inside);
            if r.clicked() {
                self.handle.send(Cmd::Toggle);
            }
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(if on { "Açık" } else { "Kapalı" }).size(24.0));
                ui.label(RichText::new(self.status()).color(MUTED));
            });
        });
    }

    fn status(&self) -> String {
        if !self.config.enabled {
            return "Tuşların olduğu gibi geçiyor. Ctrl+Alt+F8 ile her yerden açabilirsin.".into();
        }
        match &self.exe {
            _ if self.own => {
                "Aşağıdaki tuşlara basıp dene. Ctrl+Alt+F8 ile her yerden kapatabilirsin.".into()
            }
            Some(e) if self.config.runs_in(Some(e)) => format!("{e} içinde çalışıyor."),
            Some(e) => format!("{e} içinde duraklatıldı."),
            None => "Öndeki program tanınmadığı için duraklatıldı.".into(),
        }
    }

    fn keycap(&mut self, ui: &mut Ui, i: usize, side: usize, now: PairState) {
        let key = [self.config.pairs[i].a, self.config.pairs[i].b][side];
        let waiting = self.capture == Some((i, side));
        let name = if waiting { "Tuşa bas".into() } else { win::key_name(key) };
        let small = name.chars().count() > 2;
        let galley = ui.painter().layout_no_wrap(
            name.clone(),
            FontId::proportional(if small { 14.0 } else { 21.0 }),
            INK,
        );
        let size = vec2((galley.size().x + 20.0).max(92.0), 42.0);
        let (rect, r) = ui.allocate_exact_size(size, Sense::click());
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Tuşu değiştir: {name}")));
        let (held, out) = (now.0[side], now.1[side]);
        let line = if waiting || held || r.has_focus() {
            Stroke::new(2.0, SIDE[side])
        } else {
            Stroke::new(1.0, if r.hovered() { MUTED } else { EDGE })
        };
        let p = ui.painter();
        // Tuşun gövdesi; basılıyken kapak aşağı iner.
        p.rect_filled(rect, 7, EDGE);
        let top = Rect::from_min_size(
            rect.min + vec2(0.0, if held { 4.0 } else { 0.0 }),
            size - vec2(0.0, 4.0),
        );
        p.rect(top, 7, if out { SIDE[side] } else { CAP }, line, StrokeKind::Inside);
        let color = if out { Color32::WHITE } else { INK };
        let g = p.layout_no_wrap(name, galley.job.sections[0].format.font_id.clone(), color);
        p.galley(top.center() - g.size() / 2.0, g, color);
        if r.on_hover_text("Değiştirmek için tıkla").clicked() {
            self.capture = if waiting { None } else { Some((i, side)) };
            self.handle.send(Cmd::Capture(self.capture.is_some()));
            self.notice = None;
        }
    }

    /// Tuşun şeridi. Çerçeve: parmağın basılı tuttuğu. Dolgu: oyunun gördüğü.
    fn lane(&self, ui: &mut Ui, i: usize, side: usize) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::hover());
        let p = ui.painter_at(rect);
        let mid = rect.center().y;
        p.hline(rect.x_range(), mid, Stroke::new(1.0, EDGE));
        let now = Instant::now();
        let x = |t: Instant| {
            let age = now.saturating_duration_since(t).as_secs_f32() / TRACE.as_secs_f32();
            rect.right() - age.min(1.0) * rect.width()
        };
        let color = SIDE[side];
        let mut empty = true;
        for solid in [true, false] {
            let on = |s: &Vec<PairState>| {
                s.get(i).is_some_and(|s| if solid { s.1[side] } else { s.0[side] })
            };
            let mut spans = vec![];
            let mut from: Option<Instant> = None;
            for (t, s) in &self.trace {
                match (from, on(s)) {
                    (None, true) => from = Some(*t),
                    (Some(a), false) => {
                        spans.push((x(a), x(*t)));
                        from = None;
                    }
                    _ => {}
                }
            }
            spans.extend(from.map(|a| (x(a), rect.right())));
            for (l, r) in spans.into_iter().filter(|s| s.1 > rect.left()) {
                empty = false;
                let bar = Rect::from_x_y_ranges(l.min(r - 3.0)..=r, mid - 12.0..=mid + 12.0);
                if solid {
                    p.rect_filled(bar, 2, color);
                } else {
                    p.rect_stroke(bar, 2, Stroke::new(2.0, color), StrokeKind::Inside);
                }
            }
        }
        let quiet = |s: &Vec<PairState>| s.get(i).is_none_or(|s| s.0 == [false, false]);
        if empty && side == 0 && i == 0 && self.trace.iter().all(|(_, s)| quiet(s)) {
            let font = FontId::proportional(14.0);
            let g = p.layout_no_wrap("Bu iki tuşa birlikte bas ve izle".into(), font, MUTED);
            let at = pos2(rect.left() + 14.0, mid - g.size().y / 2.0);
            p.rect_filled(Rect::from_min_size(at, g.size()).expand2(vec2(8.0, 0.0)), 0, CASE);
            p.galley(at, g, MUTED);
        }
    }

    fn pairs(&mut self, ui: &mut Ui) -> bool {
        let mut changed = false;
        let mut remove = None;
        ui.heading("Tuş çiftleri");
        for i in 0..self.config.pairs.len() {
            ui.push_id(i, |ui| {
                let now =
                    self.trace.back().and_then(|(_, s)| s.get(i)).copied().unwrap_or_default();
                ui.horizontal(|ui| {
                    let pair = &mut self.config.pairs[i];
                    let shown = *pair;
                    let combo = ComboBox::from_id_salt("mod")
                        .width(230.0)
                        .selected_text(mode_text(shown.mode, &shown))
                        .show_ui(ui, |ui| {
                            for m in [
                                Mode::LastWins,
                                Mode::Neutral,
                                Mode::FirstWins,
                                Mode::PreferA,
                                Mode::PreferB,
                            ] {
                                changed |= ui
                                    .selectable_value(&mut pair.mode, m, mode_text(m, &shown))
                                    .changed();
                            }
                        });
                    let text = mode_text(shown.mode, &shown);
                    combo.response.widget_info(|| {
                        WidgetInfo::labeled(Role::ComboBox, true, format!("Kural: {text}"))
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Çifti sil").clicked() {
                            remove = Some(i);
                        }
                    });
                });
                for side in 0..2 {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        self.keycap(ui, i, side, now);
                        self.lane(ui, i, side);
                    });
                }
                ui.add_space(6.0);
            });
        }
        if !self.config.pairs.is_empty() {
            ui.label(
                RichText::new("Çerçeve senin bastığın, dolu kısım oyunun gördüğü.").color(MUTED),
            );
        }
        if let Some(i) = remove {
            self.config.pairs.remove(i);
            self.capture = None;
            self.handle.send(Cmd::Capture(false));
            self.trace.clear();
            changed = true;
        }
        ui.horizontal(|ui| {
            if ui.button("Çift ekle").clicked() {
                self.config.pairs.push(Pair { a: 0, b: 0, mode: Mode::LastWins });
                self.trace.clear();
                changed = true;
            }
            let arrows: [Key; 4] = [0x14B, 0x14D, 0x148, 0x150];
            let used =
                self.config.pairs.iter().any(|p| arrows.contains(&p.a) || arrows.contains(&p.b));
            if !used && ui.button("Ok tuşlarını ekle").clicked() {
                for c in arrows.chunks(2) {
                    self.config.pairs.push(Pair { a: c[0], b: c[1], mode: Mode::LastWins });
                }
                self.trace.clear();
                changed = true;
            }
        });
        changed
    }

    fn scope(&mut self, ui: &mut Ui) -> bool {
        let mut changed = false;
        ui.heading("Nerede çalışsın");
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 20.0;
            for (s, t) in [
                (Scope::EverywhereExcept, "Şunlar hariç her yerde"),
                (Scope::OnlyIn, "Yalnızca şunlarda"),
            ] {
                changed |= ui.radio_value(&mut self.config.scope, s, t).changed();
            }
        });
        let list = match self.config.scope {
            Scope::EverywhereExcept => &mut self.config.except,
            Scope::OnlyIn => &mut self.config.only,
        };
        ui.horizontal_wrapped(|ui| {
            let mut remove = None;
            for (i, exe) in list.iter().enumerate() {
                if ui.button(format!("{exe}  ×")).on_hover_text("Listeden çıkar").clicked() {
                    remove = Some(i);
                }
            }
            if let Some(i) = remove {
                list.remove(i);
                changed = true;
            }
            let programs = &mut self.programs;
            let combo =
                ComboBox::from_id_salt("program").selected_text("Program ekle").show_ui(ui, |ui| {
                    for name in
                        programs.iter().filter(|n| !list.iter().any(|e| e.eq_ignore_ascii_case(n)))
                    {
                        if ui.selectable_label(false, name).clicked() {
                            list.push(name.clone());
                            changed = true;
                            break;
                        }
                    }
                });
            combo
                .response
                .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, "Program ekle"));
            if combo.response.clicked() {
                *programs = win::running_programs();
            }
        });
        if self.config.scope == Scope::OnlyIn && self.config.only.is_empty() {
            ui.label(
                RichText::new(
                    "Liste boş, EasyPeek hiçbir oyunda çalışmaz. Oyunu açıp buradan ekle.",
                )
                .color(WARN),
            );
        }
        let on = Config { enabled: true, ..self.config.clone() };
        if on.runs_in(Some("cs2.exe")) {
            ui.label(
                RichText::new("CS2 resmi sunucularında bu özellik yasak, maçtan atılabilirsin.")
                    .color(WARN),
            );
        }
        changed
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        while let Ok(e) = self.events.try_recv() {
            self.on_event(e);
        }
        // Pencerenin solundan çıkan kayıtları at; en az biri başlangıç durumu olarak kalsın.
        while self.trace.get(1).is_some_and(|(t, _)| t.elapsed() > TRACE) {
            self.trace.pop_front();
        }
        // eframe ilk çizimden sonra pencereyi hep gösterir; aynı karenin sonunda gizle.
        if std::mem::take(&mut self.start_hidden) {
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
        let quitting = self.quit.load(Ordering::Relaxed);
        if quitting {
            self.tray = None;
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        if ctx.input(|i| i.viewport().close_requested())
            && !quitting
            && self.config.close_to_tray
            && self.tray.is_some()
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        CentralPanel::default().frame(Frame::new().fill(CASE)).show(ui, |ui| {
            // Kenar boşluğu içeride: kaydırma çubuğu düğmelerin üstüne binmesin.
            let inner = Frame::new().inner_margin(Margin::symmetric(24, 18));
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                inner.show(ui, |ui| {
                    self.header(ui);
                    if let Some(n) = self.notice.clone() {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(n).color(WARN));
                            if ui.button("Tamam").clicked() {
                                self.notice = None;
                            }
                        });
                    }
                    if let Some(exe) = &self.needs_admin {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{exe} yönetici yetkisiyle çalışıyor, EasyPeek ona ulaşamaz."
                                ))
                                .color(WARN),
                            );
                            if ui.button("Yönetici olarak yeniden aç").clicked()
                                && win::restart_as_admin()
                            {
                                self.quit.store(true, Ordering::Relaxed);
                            }
                        });
                    }
                    ui.add_space(8.0);
                    let mut changed = self.pairs(ui);
                    ui.add_space(8.0);
                    changed |= self.scope(ui);
                    ui.add_space(8.0);
                    ui.heading("Program");
                    changed |= ui
                        .checkbox(
                            &mut self.config.close_to_tray,
                            "Pencereyi kapatınca sağ altta çalışmaya devam et",
                        )
                        .changed();
                    let mut auto = self.autostart;
                    if ui.checkbox(&mut auto, "Windows açılınca başlat").changed() {
                        if win::set_autostart(auto) {
                            self.autostart = auto;
                        } else {
                            self.notice = Some("Windows başlangıç ayarı değiştirilemedi.".into());
                        }
                    }
                    if changed {
                        self.save();
                        self.handle.send(Cmd::Config(self.config.clone()));
                    }
                })
            });
        });
        // İz yalnızca pencere öndeyken ve ekranda hareket varken akar.
        let moving = self.trace.back().is_some_and(|(t, s)| {
            t.elapsed() < TRACE || s.iter().any(|(held, _)| held.contains(&true))
        });
        if self.own && moving {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        }
    }
}
