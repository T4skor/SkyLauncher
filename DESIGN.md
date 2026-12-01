---
name: SkyLauncher
description: Pulso, the native desktop design system for SkyLauncher.
colors:
  night: "#191724"
  rail: "#1e1b2c"
  panel: "#252239"
  panel-hi: "#2b2740"
  border: "#45405a"
  control-border: "#7c7294"
  control-hover: "#322b48"
  control-active: "#3d3156"
  paper: "#f3effc"
  muted: "#beb5ce"
  lilac: "#c9b6ff"
  lilac-hover: "#ded0ff"
  lilac-pressed: "#b096f5"
  focus: "#cbc7f9"
  grass: "#a9ccb0"
  grass-dark: "#293d39"
  gold: "#f1d094"
  stone: "#9aacc1"
  redstone: "#f0a39a"
  danger-fill: "#3c2830"
  danger-hover: "#4f2f36"
  danger-pressed: "#5e343b"
  danger-border: "#ab6a69"
typography:
  display:
    fontFamily: "Barlow Semi Condensed, egui Proportional"
    fontSize: "62px"
    fontWeight: 600
  display-compact:
    fontFamily: "Barlow Semi Condensed, egui Proportional"
    fontSize: "45px"
    fontWeight: 600
  launch-subtitle:
    fontFamily: "egui Proportional"
    fontSize: "19px"
  launch-subtitle-compact:
    fontFamily: "egui Proportional"
    fontSize: "16px"
  headline:
    fontFamily: "Barlow Semi Condensed, egui Proportional"
    fontSize: "28px"
    fontWeight: 600
  title:
    fontFamily: "Barlow Semi Condensed, egui Proportional"
    fontSize: "17px"
    fontWeight: 600
  body:
    fontFamily: "egui Proportional"
    fontSize: "15px"
  button:
    fontFamily: "egui Proportional"
    fontSize: "14px"
  caption:
    fontFamily: "egui Proportional"
    fontSize: "13px"
  badge:
    fontFamily: "egui Proportional"
    fontSize: "12px"
rounded:
  progress-track: "2px"
  badge: "3px"
  panel-control: "4px"
spacing:
  item-x: "10px"
  item-y: "8px"
  button-x: "12px"
  button-y: "7px"
  panel-inset: "16px"
  launch-banner-inset: "32px"
  launch-banner-inset-compact: "20px"
  launch-dock-inset: "10px 20px"
  navigation-inset: "4px 20px"
  page-x: "24px"
components:
  button-primary:
    backgroundColor: "{colors.lilac}"
    textColor: "{colors.night}"
    typography: "{typography.button}"
    rounded: "{rounded.panel-control}"
  button-primary-hover:
    backgroundColor: "{colors.lilac-hover}"
  button-primary-pressed:
    backgroundColor: "{colors.lilac-pressed}"
  button-quiet:
    backgroundColor: "{colors.panel-hi}"
    textColor: "{colors.paper}"
    typography: "{typography.button}"
    rounded: "{rounded.panel-control}"
  button-danger:
    backgroundColor: "{colors.danger-fill}"
    textColor: "{colors.redstone}"
    typography: "{typography.button}"
    rounded: "{rounded.panel-control}"
  button-disabled:
    backgroundColor: "{colors.panel-hi}"
    textColor: "{colors.muted}"
  text-field:
    backgroundColor: "{colors.rail}"
    textColor: "{colors.paper}"
    rounded: "{rounded.panel-control}"
  nav-item:
    textColor: "{colors.muted}"
    typography: "{typography.button}"
    rounded: "{rounded.panel-control}"
    height: "44px"
  nav-item-selected:
    textColor: "{colors.paper}"
  chip:
    backgroundColor: "{colors.panel}"
    textColor: "{colors.muted}"
    typography: "{typography.button}"
    rounded: "{rounded.panel-control}"
    height: "36px"
  chip-selected:
    backgroundColor: "{colors.control-active}"
    textColor: "{colors.paper}"
  badge-installed:
    backgroundColor: "{colors.grass-dark}"
    textColor: "{colors.grass}"
    typography: "{typography.badge}"
    rounded: "{rounded.badge}"
    height: "20px"
  option-card:
    backgroundColor: "{colors.panel}"
    textColor: "{colors.paper}"
    rounded: "{rounded.panel-control}"
  option-card-selected:
    backgroundColor: "{colors.panel-hi}"
  launch-banner:
    backgroundColor: "{colors.panel-hi}"
    textColor: "{colors.paper}"
    typography: "{typography.display}"
    padding: "{spacing.launch-banner-inset}"
  launch-banner-compact:
    typography: "{typography.display-compact}"
    padding: "{spacing.launch-banner-inset-compact}"
  launch-dock:
    backgroundColor: "{colors.rail}"
    textColor: "{colors.paper}"
    padding: "{spacing.launch-dock-inset}"
  button-launch:
    backgroundColor: "{colors.lilac}"
    textColor: "{colors.night}"
    typography: "{typography.button}"
    rounded: "{rounded.panel-control}"
    width: "180px"
    height: "44px"
  button-launch-compact:
    width: "150px"
    height: "44px"
---

# Design System: SkyLauncher

## Overview

**Direction: Pulso**

Pulso pairs a full-width block landscape with top tabs, violet surfaces and a fixed launch dock. Skins uses one studio for browsing, inspecting and applying a choice.

**Key Characteristics:**

- Dark violet shell, pale text and lilac actions.
- Top tabs with a lilac underline and a separate settings icon.
- A landscape reserved for `Jugar`, and violet stage lighting reserved for the skin preview.

The implementation is in [`src/theme.rs`](src/theme.rs), [`src/main.rs`](src/main.rs), and [`src/icons.rs`](src/icons.rs). See the [desktop surface brief](.impeccable/surfaces/src-main-rs.md) for the selected direction and [`PRODUCT.md`](PRODUCT.md) for product constraints. Interface copy remains in Spanish.

## Colors

- **Lilac (primary):** primary actions use night-colored text on lilac. The same hue marks the active tab and the layered mark.
- **Light violet (focus):** focus strokes, selection indicators, links, and in-progress fill.
- **Status:** sage green marks ready or complete, gold marks work in progress or a warning, and redstone marks errors or destructive actions. Stone is a neutral status accent, used for version metadata. Preserve text or an icon alongside status color.
- **Neutrals:** night is the canvas and primary-button ink; the top and bottom bars share a surface. Panel and panel-hi distinguish surfaces and interactive emphasis. Paper carries primary text, muted carries context, and control borders are lighter than structural rules.

## Typography

The `display` family is embedded [Barlow Semi Condensed SemiBold](assets/BarlowSemiCondensed-SemiBold.ttf), with egui's default proportional font chain as fallback. Barlow is distributed under the [SIL Open Font License 1.1](assets/Barlow-OFL.txt). Body, controls, and metadata use egui's default proportional family; the theme does not replace it.

Use Barlow for the `Minecraft` title (62 points, or 45 in compact height), page headings (28), the selected skin name (22), the brand wordmark (21) and section headings (17). The landscape's `Java Edition` subtitle uses proportional text at 19 points (16 in compact height). Ordinary body text is 15, tabs and buttons 14, captions 13, and badges 12.

## Layout

Token `px` values serialize egui logical points for tooling; they do not specify physical pixels or a CSS runtime. The viewport opens at 1120 × 820 points with a minimum of 800 × 600. Management tabs have 24-point side insets and 16-point vertical insets. The shared item gap is 10 × 8; the usual panel inset is 16.

The launch dock is pinned across the bottom on every tab. `Jugar` fills the space above it with the landscape and places the title at the lower left. At **640 points or less** in height, the title inset drops from 32 to 20 points and the launch button narrows from 180 to 150 points while staying 44 points high.

## Elevation & Depth

The bars, canvas and panels separate by tone and one-point structural strokes. A violet shade keeps the launch title legible over the landscape. On Skins the spotlight belongs only behind the player model; the controls stay on an opaque surface below.

## Shapes

The common frame and control radius is 4 points; status badges use 3 and progress tracks 2. Thin strokes and small radii keep containers square enough to align with rules. The button set, navigation icons, and state glyphs are painted as vector geometry by egui rather than drawn from an icon font.

The mark uses two layers in lilac. [`packaging/arch/skylauncher.svg`](packaging/arch/skylauncher.svg) is the scalable vector artwork. [`assets/skylauncher-icon.png`](assets/skylauncher-icon.png) is the matching raster embedded for the eframe viewport. The top bar paints the mark without the tile. Windows packaging derives the optional ICO from the same SVG.

## Components

### Buttons and fields

- **Primary / quiet / danger:** lilac marks the most prominent action, dark violet marks supporting actions, and muted red on dark red marks destructive ones. Custom buttons are at least 38 points high (44 for the shared full-width button). They interpolate the hover fill and switch to the pressed fill while held. Disabled buttons use panel-hi, muted text, and a structural border. Labels stay at 14 points and truncate on one line; button icons are hidden below 110 points of width.
- **Native controls:** the egui skin sets a one-point control border at rest, a one-point ice-blue border on hover and on open, and a two-point ice-blue active stroke (also used for keyboard focus by built-in widgets). The shared control minimum is 44 × 36, with 12 × 7 button padding. The dark input background is rail. The `Nombre de jugador` and `URL final de Microsoft` labels are associated with their `TextEdit` controls via `labelled_by`. Both fields have 10 × 8 inner padding; the former has a 250-point desired width, and the latter is full-width and masks its value.
- **Custom focus:** buttons, navigation rows, filter chips, choice cards, and help marks paint a separate two-point ice-blue outer stroke around a rectangle expanded by one point. The egui animation time is 0.10 seconds; it drives hover interpolation in the custom controls that opt into it.

### Top navigation

The top bar has the mark on the left, `Jugar`, `Versiones`, `Mods`, and `Skins` in the center, and an `Ajustes` icon on the right. Tabs are 44 points high and underline the selected item. Tooltips show the existing keyboard shortcuts; player identity belongs in the bottom dock.

### Chips, badges, and exclusive choice cards

Filter chips (36 points high) use an ice-blue border and bottom line when selected. Status badges are non-interactive, 20 points high, and can pair an icon with text such as `Instalada`; the sage badge has a dedicated dark green fill. Account choices pair a title and description with a left icon and a right radio marker. A filled dot, a stronger ice-blue border, and a slate fill distinguish the selected card; the text wraps and card height can grow beyond its 78-point minimum.

### Launch landscape

[`assets/launch-landscape.png`](assets/launch-landscape.png) is an original 1440 × 810 block landscape rendered offline in Blender, with provenance embedded in the PNG. The app embeds it locally and uses a cover crop biased slightly right and down. If decoding fails, the slate fallback keeps the title visible; the dock does not depend on the image.

### Launch dock and status

The dock insets are 20 × 10 points. Its row shows `Cuenta`, `Versión`, and `Loader` before the right-aligned lilac action. The account control opens the `Cuenta` window for profile or session management. The selected base version and loader define the launch target, which is distinct from what's already installed.

The action reads `Jugar` when the selected target is installed, `Instalar y jugar` when the version or loader is missing, and `En curso…` while busy. Before a player is ready it offers `Elegir nombre` or `Conectar cuenta`. The first local profile can be saved and launched in one action; Microsoft returns automatically from the browser when a compatible application ID is configured. The dock keeps status directly below the row: readiness, installation needs, blockers, and skin-support notices use muted text; active work adds a spinner and progress bar; errors use redstone text and a warning icon.

### Skin studio

The left pane keeps search and PNG import above the scrollable personal library. It shows skins activated on local profiles and the active Microsoft skin when signed in. Choosing a tile keeps the gallery in place. The right pane previews the actual PNG atlas, supports front/back and Classic/Slim, and labels the active account and application state. Reset, removal, and publishing for servers stay under their corresponding disclosures.

## Do's and Don'ts

- **Do** keep account, version, loader, launch action, and feedback together in the bottom dock.
- **Do** pair state color with a label, icon, rule, or filled marker.
- **Don't** put launch controls over the landscape or repeat the landscape on management screens.
- **Don't** use lilac fills for routine controls or substitute hover feedback for keyboard focus.
