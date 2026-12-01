use crate::icons::{self, Icon};
use eframe::egui::{
    self, Align2, Color32, FontData, FontFamily, FontId, Pos2, Rect, Response, RichText, Sense,
    Stroke, StrokeKind, Ui, Vec2,
};
use std::sync::Arc;

// Pulso: matte violet surfaces, lilac actions and soft white type.
pub const NIGHT: Color32 = Color32::from_rgb(0x19, 0x17, 0x24);
pub const RAIL: Color32 = Color32::from_rgb(0x1e, 0x1b, 0x2c);
pub const PANEL: Color32 = Color32::from_rgb(0x25, 0x22, 0x39);
pub const PANEL_HI: Color32 = Color32::from_rgb(0x2b, 0x27, 0x40);
pub const BORDER: Color32 = Color32::from_rgb(0x45, 0x40, 0x5a);
const CONTROL_BORDER: Color32 = Color32::from_rgb(0x7c, 0x72, 0x94);
const CONTROL_HOVER: Color32 = Color32::from_rgb(0x32, 0x2b, 0x48);
const CONTROL_ACTIVE: Color32 = Color32::from_rgb(0x3d, 0x31, 0x56);
pub const TEXT: Color32 = Color32::from_rgb(0xf3, 0xef, 0xfc);
pub const MUTED: Color32 = Color32::from_rgb(0xbe, 0xb5, 0xce);
const LILAC: Color32 = Color32::from_rgb(0xc9, 0xb6, 0xff);
pub const SKY_BLUE: Color32 = Color32::from_rgb(0xcb, 0xc7, 0xf9);
pub const GRASS: Color32 = Color32::from_rgb(0xa9, 0xcc, 0xb0);
pub const GRASS_DARK: Color32 = Color32::from_rgb(0x29, 0x3d, 0x39);
pub const GOLD: Color32 = Color32::from_rgb(0xf1, 0xd0, 0x94);
pub const STONE: Color32 = Color32::from_rgb(0x9a, 0xac, 0xc1);
pub const REDSTONE: Color32 = Color32::from_rgb(0xf0, 0xa3, 0x9a);
pub const INK: Color32 = NIGHT;

pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "barlow".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/BarlowSemiCondensed-SemiBold.ttf"
        ))),
    );
    let mut chain = vec!["barlow".to_owned()];
    if let Some(fallback) = fonts.families.get(&FontFamily::Proportional) {
        chain.extend(fallback.iter().cloned());
    }
    fonts
        .families
        .insert(FontFamily::Name("display".into()), chain);
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.panel_fill = Color32::TRANSPARENT;
    style.visuals.window_fill = PANEL;
    style.visuals.window_stroke = Stroke::new(1_f32, BORDER);
    style.visuals.window_corner_radius = 4.into();
    style.visuals.extreme_bg_color = RAIL;
    style.visuals.faint_bg_color = Color32::from_white_alpha(5);
    style.visuals.selection.bg_fill = CONTROL_ACTIVE;
    style.visuals.selection.stroke = Stroke::new(1_f32, SKY_BLUE);
    style.visuals.hyperlink_color = SKY_BLUE;
    style.visuals.warn_fg_color = GOLD;
    style.visuals.error_fg_color = REDSTONE;
    for (widget, fill) in [
        (&mut style.visuals.widgets.noninteractive, PANEL),
        (&mut style.visuals.widgets.inactive, PANEL_HI),
        (&mut style.visuals.widgets.hovered, CONTROL_HOVER),
        (&mut style.visuals.widgets.active, CONTROL_ACTIVE),
        (&mut style.visuals.widgets.open, PANEL_HI),
    ] {
        widget.corner_radius = 4.into();
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.bg_stroke = Stroke::new(1_f32, CONTROL_BORDER);
        widget.fg_stroke = Stroke::new(1_f32, TEXT);
        widget.expansion = 0.;
    }
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, BORDER);
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1_f32, SKY_BLUE);
    // egui uses the active visuals for keyboard-focused built-in controls.
    style.visuals.widgets.active.bg_stroke = Stroke::new(2_f32, SKY_BLUE);
    style.visuals.widgets.open.bg_stroke = Stroke::new(1_f32, SKY_BLUE);
    style.spacing.item_spacing = Vec2::new(10., 8.);
    style.spacing.button_padding = Vec2::new(12., 7.);
    style.spacing.interact_size = Vec2::new(44., 36.);
    style.spacing.text_edit_width = 320.;
    style.spacing.slider_width = 220.;
    style.spacing.icon_width = 16.;
    style.spacing.icon_width_inner = 10.;
    style.spacing.icon_spacing = 8.;
    style.animation_time = 0.10;
    style
        .text_styles
        .insert(egui::TextStyle::Heading, display(28.));
    style
        .text_styles
        .insert(egui::TextStyle::Body, egui::FontId::proportional(15.));
    style
        .text_styles
        .insert(egui::TextStyle::Button, FontId::proportional(14.));
    style
        .text_styles
        .insert(egui::TextStyle::Small, egui::FontId::proportional(13.));
    ctx.set_style(style);
}

pub fn background(ctx: &egui::Context) {
    ctx.layer_painter(egui::LayerId::background())
        .rect_filled(ctx.screen_rect(), 0., NIGHT);
}

pub fn panel() -> egui::Frame {
    egui::Frame::new()
        .fill(PANEL)
        .stroke(Stroke::new(1_f32, BORDER))
        .corner_radius(4)
        .inner_margin(16)
}

pub fn load_landscape(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let image = image::load_from_memory_with_format(
        include_bytes!("../assets/launch-landscape.png"),
        image::ImageFormat::Png,
    )
    .ok()?
    .into_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Some(ctx.load_texture(
        "launch_landscape",
        egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()),
        egui::TextureOptions::LINEAR,
    ))
}

pub fn launch_banner(
    ui: &mut Ui,
    landscape: Option<&egui::TextureHandle>,
    height: f32,
    compact: bool,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0., PANEL_HI);
    if let Some(image) = landscape {
        let size = image.size_vec2();
        let cover = (rect.width() / size.x).max(rect.height() / size.y);
        let visible = rect.size() / cover / size;
        let offset = (Vec2::splat(1.) - visible) * Vec2::new(0.62, 0.55);
        let uv = Rect::from_min_size(offset.to_pos2(), visible);
        painter.image(image.id(), rect, uv, Color32::WHITE);
    }
    let mut shade = egui::Mesh::default();
    shade.colored_vertex(
        rect.left_top(),
        Color32::from_rgba_unmultiplied(26, 14, 44, 90),
    );
    shade.colored_vertex(rect.right_top(), Color32::TRANSPARENT);
    shade.colored_vertex(
        rect.left_bottom(),
        Color32::from_rgba_unmultiplied(27, 17, 44, 240),
    );
    shade.colored_vertex(
        rect.right_bottom(),
        Color32::from_rgba_unmultiplied(27, 17, 44, 105),
    );
    shade.add_triangle(0, 1, 2);
    shade.add_triangle(1, 3, 2);
    painter.add(egui::Shape::mesh(shade));
    let inset = if compact { 20. } else { 32. };
    let title_area = rect.shrink(inset);
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(title_area)
            .layout(egui::Layout::bottom_up(egui::Align::Min)),
        |ui| {
            ui.spacing_mut().item_spacing.y = 1.;
            ui.label(
                RichText::new("Java Edition")
                    .size(if compact { 16. } else { 19. })
                    .color(TEXT),
            );
            ui.label(
                RichText::new("Minecraft")
                    .font(display(if compact { 45. } else { 62. }))
                    .color(TEXT),
            );
        },
    );
}

pub fn header(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 4.;
        ui.label(RichText::new(title).font(display(28.)).color(TEXT));
        if !subtitle.is_empty() {
            ui.label(RichText::new(subtitle).size(14.).color(MUTED));
        }
    });
    ui.add_space(6.);
}

pub fn version_option(ui: &mut Ui, name: &str, selected: bool, width: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 38.), Sense::click());
    let fill = if selected {
        CONTROL_ACTIVE
    } else if response.hovered() {
        PANEL_HI
    } else {
        Color32::TRANSPARENT
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 4., fill);
    if selected {
        painter.vline(
            rect.left() + 1.,
            rect.top() + 7. ..=rect.bottom() - 7.,
            Stroke::new(2_f32, LILAC),
        );
    }
    let mut label =
        egui::text::LayoutJob::simple(name.to_owned(), display(17.), TEXT, (width - 24.).max(1.));
    label.wrap.max_rows = 1;
    label.wrap.break_anywhere = true;
    let galley = painter.layout_job(label);
    painter.galley(
        rect.left_center() + Vec2::new(12., -galley.size().y * 0.5),
        galley,
        TEXT,
    );
    if response.has_focus() {
        focus_ring(painter, rect);
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            ui.is_enabled(),
            selected,
            name,
        )
    });
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn focus_ring(painter: &egui::Painter, rect: Rect) {
    painter.rect_stroke(
        rect.expand(1.),
        4.,
        Stroke::new(2_f32, SKY_BLUE),
        StrokeKind::Outside,
    );
}

/// Marca de ayuda discreta: el texto largo vive aquí, no en la página.
pub fn help(ui: &mut Ui, text: &str) {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(22.), Sense::click());
    if response.clicked() {
        response.request_focus();
    }
    if response.has_focus() && ui.input(|input| input.key_pressed(egui::Key::Escape)) {
        response.surrender_focus();
    }
    let painter = ui.painter();
    painter.circle_stroke(rect.center(), 7., Stroke::new(1.2_f32, MUTED));
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        "?",
        FontId::proportional(11.),
        MUTED,
    );
    if response.has_focus() {
        focus_ring(painter, rect);
        response.show_tooltip_text(text);
    }
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            ui.is_enabled(),
            format!("Ayuda: {text}"),
        )
    });
    response
        .on_hover_text(text)
        .on_hover_cursor(egui::CursorIcon::Help);
}

pub fn icon(ui: &mut Ui, icon: Icon, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    icons::paint(ui.painter(), rect, icon, color, 1.7);
}

pub fn block<R>(
    ui: &mut Ui,
    accent: Color32,
    title: &str,
    description: &str,
    contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    egui::Frame::new().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let rule = ui.next_widget_position() + Vec2::new(0., 0.5);
        ui.painter().hline(
            rule.x..=rule.x + ui.available_width(),
            rule.y,
            Stroke::new(1_f32, BORDER),
        );
        ui.painter().hline(
            rule.x..=rule.x + 18_f32.min(ui.available_width()),
            rule.y,
            Stroke::new(1_f32, if accent == GRASS { SKY_BLUE } else { accent }),
        );
        ui.add_space(9.);
        ui.horizontal(|ui| {
            ui.label(RichText::new(title).font(display(17.)).color(TEXT));
            if !description.is_empty() {
                help(ui, description);
            }
        });
        contents(ui)
    })
}

pub fn caption(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(13.).color(MUTED));
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Primary,
    Quiet,
    Danger,
}

fn tone_colors(tone: Tone) -> (Color32, Color32, Color32, Color32, Color32) {
    match tone {
        Tone::Primary => (
            LILAC,
            Color32::from_rgb(222, 208, 255),
            Color32::from_rgb(176, 150, 245),
            INK,
            Color32::TRANSPARENT,
        ),
        Tone::Quiet => (
            PANEL_HI,
            CONTROL_HOVER,
            CONTROL_ACTIVE,
            TEXT,
            CONTROL_BORDER,
        ),
        Tone::Danger => (
            Color32::from_rgb(60, 40, 48),
            Color32::from_rgb(79, 47, 54),
            Color32::from_rgb(94, 52, 59),
            REDSTONE,
            Color32::from_rgb(171, 106, 105),
        ),
    }
}

pub fn button_sized(ui: &mut Ui, text: &str, tone: Tone, size: Vec2) -> Response {
    button_state(ui, text, tone, size, ui.is_enabled())
}

/// Botón con estado explícito: permite desactivarlo sin que egui difumine todo el `Ui`.
pub fn button_state(ui: &mut Ui, text: &str, tone: Tone, size: Vec2, enabled: bool) -> Response {
    button_icon_state(ui, None, text, tone, size, enabled)
}

/// Igual que `button_state`, con un icono vectorial a la izquierda del texto.
pub fn button_icon_state(
    ui: &mut Ui,
    icon: Option<Icon>,
    text: &str,
    tone: Tone,
    size: Vec2,
    enabled: bool,
) -> Response {
    let enabled = enabled && ui.is_enabled();
    let height = size.y.max(38.);
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(size.x, height),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let hover = if enabled {
        ui.ctx().animate_bool(response.id, response.hovered())
    } else {
        0.
    };
    let pressed = enabled && response.is_pointer_button_down_on();
    let (base, hover_fill, pressed_fill, ink, border) = tone_colors(tone);
    let (fill, ink, border) = if !enabled {
        (PANEL_HI, MUTED, BORDER)
    } else if pressed {
        (pressed_fill, ink, border)
    } else {
        (base.lerp_to_gamma(hover_fill, hover), ink, border)
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        4.,
        fill,
        Stroke::new(1_f32, border),
        StrokeKind::Inside,
    );
    if response.has_focus() {
        focus_ring(painter, rect);
    }
    draw_label(painter, rect, icon, text, ink);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, text));
    if enabled {
        response
            .on_hover_text(text)
            .on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

/// Preserve a readable type size; long labels truncate rather than shrink.
fn draw_label(painter: &egui::Painter, rect: Rect, icon: Option<Icon>, text: &str, color: Color32) {
    let painter = painter.with_clip_rect(painter.clip_rect().intersect(rect.shrink(4.)));
    let icon = icon.filter(|_| rect.width() >= 110.);
    let icon_size = 17.;
    let gap = 8.;
    let base = FontId::proportional(14.);
    let margin = if icon.is_some() { 28. } else { 20. };
    let room = (rect.width() - margin).max(1.) - if icon.is_some() { icon_size + gap } else { 0. };
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), base, color, room.max(1.));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = painter.layout_job(job);
    let group = if icon.is_some() {
        icon_size + gap + galley.size().x
    } else {
        galley.size().x
    };
    let left = rect.center().x - group / 2.;
    if let Some(icon) = icon {
        let slot = Rect::from_center_size(
            Pos2::new(left + icon_size / 2., rect.center().y),
            Vec2::splat(icon_size),
        );
        icons::paint(&painter, slot, icon, color, 1.6);
        painter.galley(
            Pos2::new(
                left + icon_size + gap,
                rect.center().y - galley.size().y / 2.,
            ),
            galley,
            color,
        );
    } else {
        painter.galley(rect.center() - galley.size() / 2., galley, color);
    }
}

pub fn button(ui: &mut Ui, text: &str, tone: Tone) -> Response {
    let width = ui.available_width();
    button_sized(ui, text, tone, Vec2::new(width, 44.))
}

// Full-width variant retained as part of the shared component vocabulary.
#[allow(dead_code)]
pub fn button_icon(ui: &mut Ui, icon: Icon, text: &str, tone: Tone) -> Response {
    let width = ui.available_width();
    button_icon_state(
        ui,
        Some(icon),
        text,
        tone,
        Vec2::new(width, 44.),
        ui.is_enabled(),
    )
}

pub fn chip(ui: &mut Ui, selected: bool, text: &str) -> bool {
    let font = FontId::proportional(14.);
    let galley =
        ui.fonts(|fonts| fonts.layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER));
    let size = Vec2::new(galley.size().x + 30., 36.);
    let enabled = ui.is_enabled();
    let (rect, response) = ui.allocate_exact_size(
        size,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let hover = if enabled {
        ui.ctx().animate_bool(response.id, response.hovered())
    } else {
        0.
    };
    let painter = ui.painter();
    let (fill, stroke, color) = if selected {
        (CONTROL_ACTIVE, Stroke::new(1_f32, SKY_BLUE), TEXT)
    } else {
        (
            PANEL.lerp_to_gamma(CONTROL_HOVER, hover),
            Stroke::new(1_f32, CONTROL_BORDER),
            if hover > 0.5 { TEXT } else { MUTED },
        )
    };
    painter.rect(rect, 4., fill, stroke, StrokeKind::Inside);
    if selected {
        painter.line_segment(
            [
                Pos2::new(rect.left() + 12., rect.bottom() - 4.),
                Pos2::new(rect.right() - 12., rect.bottom() - 4.),
            ],
            Stroke::new(1_f32, SKY_BLUE),
        );
    }
    painter.galley(
        rect.center() - galley.size() / 2.,
        galley,
        if enabled {
            color
        } else {
            color.gamma_multiply(0.6)
        },
    );
    if response.has_focus() {
        focus_ring(painter, rect);
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, enabled, selected, text)
    });
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
        && enabled
}

/// Tarjeta de elección exclusiva: toda la superficie es clicable y el estado
/// seleccionado no depende solo del color (círculo relleno + borde + icono).
pub fn option_card(
    ui: &mut Ui,
    icon: Icon,
    selected: bool,
    title: &str,
    description: &str,
) -> bool {
    let width = ui.available_width();
    let text_width = (width - 88.).max(1.);
    let title_galley = ui.painter().layout(
        title.to_owned(),
        FontId::proportional(15.),
        TEXT,
        text_width,
    );
    let description_galley = ui.painter().layout(
        description.to_owned(),
        FontId::proportional(13.),
        MUTED,
        text_width,
    );
    let height = (28. + title_galley.size().y + 6. + description_galley.size().y).max(78.);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let hover = if ui.is_enabled() {
        ui.ctx().animate_bool(response.id, response.hovered())
    } else {
        0.
    };
    let painter = ui.painter();
    let fill = if selected {
        PANEL_HI
    } else {
        PANEL.lerp_to_gamma(CONTROL_HOVER, hover)
    };
    painter.rect(
        rect,
        4.,
        fill,
        Stroke::new(
            if selected { 1.5_f32 } else { 1.0_f32 },
            if selected { SKY_BLUE } else { CONTROL_BORDER },
        ),
        StrokeKind::Inside,
    );
    let slot = Rect::from_center_size(
        Pos2::new(rect.left() + 28., rect.center().y),
        Vec2::splat(34.),
    );
    icons::paint(
        painter,
        slot,
        icon,
        if selected { SKY_BLUE } else { MUTED },
        1.8,
    );
    let dot = Pos2::new(rect.right() - 22., rect.top() + 22.);
    painter.circle_stroke(
        dot,
        7.,
        Stroke::new(1.5_f32, if selected { SKY_BLUE } else { STONE }),
    );
    if selected {
        painter.circle_filled(dot, 3.5, SKY_BLUE);
    }
    let text_x = rect.left() + 54.;
    let title_pos = Pos2::new(text_x, rect.top() + 14.);
    let description_pos = title_pos + Vec2::new(0., title_galley.size().y + 6.);
    painter.galley(title_pos, title_galley, TEXT);
    painter.galley(description_pos, description_galley, MUTED);
    if response.has_focus() {
        focus_ring(painter, rect);
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::RadioButton,
            ui.is_enabled(),
            selected,
            title,
        )
    });
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
        && ui.is_enabled()
}

pub fn badge(ui: &mut Ui, text: &str, color: Color32) {
    let font = FontId::proportional(12.);
    let galley = ui.fonts(|fonts| fonts.layout_no_wrap(text.to_owned(), font, color));
    let (rect, _) = ui.allocate_exact_size(Vec2::new(galley.size().x + 16., 20.), Sense::hover());
    let painter = ui.painter();
    status_fill(painter, rect, color);
    painter.galley(rect.center() - galley.size() / 2., galley, color);
}

/// Insignia con icono: se usa para estados que conviene reconocer de un vistazo.
pub fn badge_icon(ui: &mut Ui, icon: Icon, text: &str, color: Color32) {
    let font = FontId::proportional(12.);
    let galley = ui.fonts(|fonts| fonts.layout_no_wrap(text.to_owned(), font, color));
    let width = galley.size().x + 38.;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 20.), Sense::hover());
    let painter = ui.painter();
    status_fill(painter, rect, color);
    let slot = Rect::from_center_size(
        Pos2::new(rect.left() + 13., rect.center().y),
        Vec2::splat(11.),
    );
    icons::paint(painter, slot, icon, color, 1.4);
    painter.galley(
        Pos2::new(rect.left() + 23., rect.center().y - galley.size().y / 2.),
        galley,
        color,
    );
}

fn status_fill(painter: &egui::Painter, rect: Rect, color: Color32) {
    let fill = if color == GRASS {
        GRASS_DARK
    } else {
        color.gamma_multiply(0.14)
    };
    painter.rect_filled(rect, 3., fill);
}

pub fn progress(ui: &mut Ui, value: f32) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 12.), Sense::hover());
    let progress = value.clamp(0., 1.);
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::new(egui::WidgetType::ProgressIndicator);
        info.value = Some((f64::from(progress) * 100.).floor());
        info
    });
    let painter = ui.painter();
    let track = Rect::from_center_size(rect.center(), Vec2::new(rect.width(), 5.));
    painter.rect_filled(track, 2., CONTROL_ACTIVE);
    let width = track.width() * progress;
    if width > 0. {
        let fill = Rect::from_min_size(track.min, Vec2::new(width, track.height()));
        painter.rect_filled(fill, 2., if progress >= 1. { GRASS } else { SKY_BLUE });
    }
}

pub fn nav(ui: &mut Ui, index: usize, selected: bool, name: &str) -> bool {
    let icon_only = index == 4;
    let width = if icon_only { 38. } else { 94. };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 44.), Sense::click());
    let response = response.on_hover_text(format!("{name} · Ctrl+{}", index + 1));
    let painter = ui.painter();
    let color = if selected || response.hovered() {
        TEXT
    } else {
        MUTED
    };
    if icon_only {
        let slot = Rect::from_center_size(rect.center(), Vec2::splat(32.));
        painter.rect(
            slot,
            5.,
            if selected || response.hovered() {
                PANEL_HI
            } else {
                PANEL
            },
            Stroke::new(1_f32, if selected { LILAC } else { BORDER }),
            StrokeKind::Inside,
        );
        icons::paint(painter, slot.shrink(8.), Icon::Sliders, color, 1.7);
    } else {
        if response.hovered() {
            painter.rect_filled(rect.shrink(3.), 4., PANEL);
        }
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            name,
            FontId::proportional(14.),
            color,
        );
        if selected {
            painter.hline(
                (rect.left() + 14.)..=(rect.right() - 14.),
                rect.bottom() - 1.,
                Stroke::new(2_f32, LILAC),
            );
        }
    }
    if response.has_focus() {
        focus_ring(painter, rect.shrink(2.));
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            ui.is_enabled(),
            selected,
            name,
        )
    });
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

pub fn brand(ui: &mut Ui) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(26.), Sense::hover());
        let at = |x, y| rect.min + Vec2::new(x, y);
        let stroke = Stroke::new(1.8_f32, LILAC);
        ui.painter().add(egui::Shape::closed_line(
            vec![at(2., 11.), at(13., 4.), at(24., 11.), at(13., 18.)],
            stroke,
        ));
        ui.painter().add(egui::Shape::line(
            vec![at(2., 16.), at(13., 23.), at(24., 16.)],
            stroke,
        ));
        ui.label(RichText::new("SkyLauncher").font(display(21.)).color(TEXT));
    });
}

pub fn skin_stage(ui: &mut Ui, width: f32, height: f32, contents: impl FnOnce(&mut Ui)) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0., Color32::from_rgb(34, 27, 50));
    let center = rect.center() + Vec2::new(0., height * 0.15);
    let mut light = egui::Mesh::default();
    light.colored_vertex(center, Color32::from_rgb(90, 69, 126));
    let segments = 32;
    for step in 0..segments {
        let (sin, cos) = (step as f32 * std::f32::consts::TAU / segments as f32).sin_cos();
        light.colored_vertex(
            center + Vec2::new(cos * width * 0.53, sin * height * 0.65),
            Color32::TRANSPARENT,
        );
    }
    for step in 0..segments {
        light.add_triangle(0, step + 1, (step + 1) % segments + 1);
    }
    painter.add(egui::Shape::mesh(light));
    let mut stage = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink(8.))
            .layout(egui::Layout::top_down(egui::Align::Center)),
    );
    stage.set_clip_rect(stage.clip_rect().intersect(rect));
    contents(&mut stage);
}

/// Front-facing paper doll using the real skin atlas, including the outer layer.
pub fn skin_preview(ui: &mut Ui, texture: &egui::TextureHandle, slim: bool, height: f32) {
    let scale = height / 32.;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(20. * scale, height + 12.), Sense::hover());
    let origin = rect.left_top() + Vec2::new(2. * scale, 4.);
    let modern = texture.size()[1] == 64;
    let arm = if slim && modern { 3. } else { 4. };
    let part = |x: f32, y: f32, w: f32, h: f32, u: f32, v: f32| {
        let target = Rect::from_min_size(origin + Vec2::new(x, y) * scale, Vec2::new(w, h) * scale);
        let uv = Rect::from_min_size(
            Pos2::new(u / 64., v / texture.size()[1] as f32),
            Vec2::new(w / 64., h / texture.size()[1] as f32),
        );
        ui.painter().image(texture.id(), target, uv, Color32::WHITE);
    };
    part(4., 0., 8., 8., 8., 8.);
    part(4., 8., 8., 12., 20., 20.);
    part(4. - arm, 8., arm, 12., 44., 20.);
    part(
        12.,
        8.,
        arm,
        12.,
        if modern { 36. } else { 44. },
        if modern { 52. } else { 20. },
    );
    part(4., 20., 4., 12., 4., 20.);
    part(
        8.,
        20.,
        4.,
        12.,
        if modern { 20. } else { 4. },
        if modern { 52. } else { 20. },
    );
    if modern {
        part(4., 8., 8., 12., 20., 36.);
        part(4. - arm, 8., arm, 12., 44., 36.);
        part(12., 8., arm, 12., 52., 52.);
        part(4., 20., 4., 12., 4., 36.);
        part(8., 20., 4., 12., 4., 52.);
    }
    part(4., 0., 8., 8., 40., 8.);
}
