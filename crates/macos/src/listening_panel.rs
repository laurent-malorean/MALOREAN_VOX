//! `ListeningPanel` : la fenêtre du panneau d'écoute. Panneau non activant, sans bordure, de niveau flottant : il ne
//! devient jamais fenêtre clé et ne prend jamais le focus (`panneau-d-ecoute.sans-focus`, seul endroit). Il applique
//! ce que décident `presentation` (contenu) et `panel_layout` (taille, place) ; il ne décide de rien.
// exception: unsafe_code — appels d'AppKit par objc2 (méthodes générées depuis les en-têtes d'Apple, non sûres) — revoir: 2027-03-01
#![expect(unsafe_code, reason = "appels d'AppKit par objc2")]

use crate::accessibility_ids;
use crate::front_window::front_window_frame;
use crate::panel_layout::{
    self, BAR_COUNT, Placement, Rect, ScreenFrame, ScreenId, Shape, panel_frame, panel_size,
};
use crate::presentation::{Glyph, PanelContent};
use crate::texts::{TextKey, Texts};
use domain::dictation::{MicLevel, PanelView};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityAnnouncementKey,
    NSAccessibilityAnnouncementRequestedNotification, NSAccessibilityImageRole,
    NSAccessibilityLevelIndicatorRole, NSAccessibilityPostNotificationWithUserInfo,
    NSAccessibilityPriorityKey, NSAccessibilityPriorityLevel, NSApplication, NSBackingStoreType,
    NSBox, NSBoxType, NSColor, NSControlSize, NSFloatingWindowLevel, NSFont, NSImage, NSImageView,
    NSLineBreakMode, NSPanel, NSProgressIndicator, NSProgressIndicatorStyle, NSScreen, NSTextField,
    NSTitlePosition, NSView, NSVisualEffectBlendingMode, NSVisualEffectMaterial,
    NSVisualEffectState, NSVisualEffectView, NSWindowAnimationBehavior, NSWindowCollectionBehavior,
    NSWindowStyleMask,
};
use objc2_foundation::{NSDictionary, NSNumber, NSPoint, NSRect, NSSize, NSString, ns_string};
use std::cell::Cell;

/// Symbole du pictogramme d'avertissement.
const WARNING_SYMBOL: &str = "exclamationmark.triangle.fill";
/// Corps du texte du panneau.
const TEXT_SIZE: f64 = 13.0;

/// Le panneau d'écoute. Vit sur le fil principal.
#[derive(Debug)]
pub struct ListeningPanel {
    texts: Texts,
    panel: Retained<NSPanel>,
    background: Retained<NSVisualEffectView>,
    indicator: Retained<NSBox>,
    level: Retained<NSView>,
    bars: Vec<Retained<NSBox>>,
    progress: Retained<NSProgressIndicator>,
    warning: Retained<NSImageView>,
    text: Retained<NSTextField>,
    content: Cell<Option<PanelContent>>,
    kept: Cell<Option<ScreenId>>,
}

impl ListeningPanel {
    /// Un panneau caché, aux textes de `texts`.
    #[must_use]
    pub fn new(mtm: MainThreadMarker, texts: Texts) -> Self {
        let panel = new_panel(mtm, &texts);
        let background = new_background(mtm);
        panel.setContentView(Some(&background));
        let indicator = new_box(mtm, &NSColor::systemRedColor(), 5.0);
        indicator.setAccessibilityElement(true);
        indicator.setAccessibilityRole(Some(unsafe { NSAccessibilityImageRole }));
        indicator.setAccessibilityLabel(Some(&NSString::from_str(
            texts.get(TextKey::ListeningIndicator),
        )));
        indicator.setAccessibilityIdentifier(Some(&NSString::from_str(
            accessibility_ids::LISTENING_INDICATOR,
        )));
        let level = new_level(mtm, &texts);
        let bars = (0..BAR_COUNT)
            .map(|_| {
                let bar = new_box(mtm, &NSColor::labelColor(), 1.5);
                bar.setAccessibilityElement(false);
                level.addSubview(&bar);
                bar
            })
            .collect();
        let progress = new_progress(mtm);
        let warning = new_warning(mtm);
        let text = new_text(mtm);
        Self {
            texts,
            panel,
            background,
            indicator,
            level,
            bars,
            progress,
            warning,
            text,
            content: Cell::new(None),
            kept: Cell::new(None),
        }
    }

    /// La fenêtre (lue par les tests, comme le pilote lit l'accessibilité).
    #[must_use]
    pub fn window(&self) -> &NSPanel {
        &self.panel
    }

    /// Montre `view` ; `Hidden` cache le panneau et oublie l'écran gardé.
    pub fn show(&self, view: PanelView) {
        let content = PanelContent::of(view);
        self.content.set(content);
        match content {
            None => {
                self.panel.orderOut(None);
                self.kept.set(None);
            }
            Some(PanelContent::Bars { indicator }) => self.show_bars(indicator),
            Some(PanelContent::Text {
                glyph,
                text,
                message,
            }) => self.show_text(glyph, self.texts.get(text), message),
        }
    }

    /// Montre `text` comme un message : sert au panneau d'essai, qui montre un texte de test allongé.
    pub fn show_message(&self, text: &str) {
        self.content.set(Some(PanelContent::Text {
            glyph: Glyph::Warning,
            text: TextKey::Message,
            message: true,
        }));
        self.show_text(Glyph::Warning, text, true);
    }

    /// Montre le niveau du micro ; ignoré hors démarrage et écoute (aucun redessin d'un panneau caché).
    pub fn show_level(&self, level: MicLevel) {
        if matches!(self.content.get(), Some(PanelContent::Bars { .. })) {
            self.apply_level(level);
        }
    }

    fn show_bars(&self, indicator: bool) {
        self.clear();
        self.background.addSubview(&self.level);
        self.level.setFrame(ns_rect(Rect {
            x: 0.0,
            y: 0.0,
            width: panel_layout::BARS_WIDTH,
            height: panel_layout::ONE_LINE_HEIGHT,
        }));
        if indicator {
            self.indicator
                .setFrame(ns_rect(panel_layout::indicator_frame()));
            self.background.addSubview(&self.indicator);
        }
        self.apply_level(MicLevel::ZERO);
        self.place(panel_size(Shape::Bars));
    }

    fn show_text(&self, glyph: Glyph, text: &str, message: bool) {
        self.clear();
        let string = NSString::from_str(text);
        let text_width = measured_width(self.panel.mtm(), &string);
        let size = panel_size(Shape::Text { text_width });
        let layout = panel_layout::text_layout(size, text_width);
        let glyph_view: &NSView = match glyph {
            Glyph::Progress => {
                unsafe { self.progress.startAnimation(None) };
                &self.progress
            }
            Glyph::Warning => &self.warning,
        };
        glyph_view.setFrame(ns_rect(layout.glyph));
        self.background.addSubview(glyph_view);
        self.text.setStringValue(&string);
        self.text.setFrame(ns_rect(layout.text));
        if message {
            self.text
                .setAccessibilityLabel(Some(&NSString::from_str(self.texts.get(TextKey::Message))));
            self.text
                .setAccessibilityIdentifier(Some(&NSString::from_str(accessibility_ids::MESSAGE)));
        } else {
            self.text.setAccessibilityLabel(None);
            self.text.setAccessibilityIdentifier(None);
        }
        self.background.addSubview(&self.text);
        self.place(size);
        if message {
            announce(self.panel.mtm(), &string);
        }
    }

    /// Retire tout le contenu du panneau.
    fn clear(&self) {
        unsafe { self.progress.stopAnimation(None) };
        for view in [
            &*self.level,
            &self.indicator,
            &self.progress,
            &self.warning,
            &self.text,
        ] {
            view.removeFromSuperview();
        }
    }

    fn apply_level(&self, level: MicLevel) {
        for (bar, frame) in self.bars.iter().zip(panel_layout::bar_frames(level)) {
            bar.setFrame(ns_rect(frame));
        }
        let value = NSNumber::new_f32(level.value());
        unsafe { self.level.setAccessibilityValue(Some(&value)) };
    }

    /// Place le panneau : écran gardé depuis l'apparition, sinon celui de l'application au premier plan.
    fn place(&self, size: panel_layout::Size) {
        let mtm = self.panel.mtm();
        let screens = screen_frames(mtm);
        let front = if self.kept.get().is_none() {
            front_window_frame(&screens)
        } else {
            None
        };
        let Some(Placement { screen, frame }) = panel_frame(&screens, self.kept.get(), front, size)
        else {
            // Aucun écran branché : rien à montrer, nulle part.
            return;
        };
        self.kept.set(Some(screen));
        self.panel.setFrame_display(ns_rect(frame), true);
        if let Some(layer) = self.background.layer() {
            layer.setCornerRadius(frame.height / 2.0);
        }
        self.panel.orderFrontRegardless();
    }
}

/// La largeur du texte sur une seule ligne, au corps du panneau.
fn measured_width(mtm: MainThreadMarker, text: &NSString) -> f64 {
    let label = NSTextField::labelWithString(text, mtm);
    label.setFont(Some(&NSFont::systemFontOfSize(TEXT_SIZE)));
    label.intrinsicContentSize().width
}

/// Annonce `text` par VoiceOver, priorité haute : le panneau ne prend jamais le focus.
pub(crate) fn announce(mtm: MainThreadMarker, text: &NSString) {
    let application = NSApplication::sharedApplication(mtm);
    let priority = NSNumber::new_isize(NSAccessibilityPriorityLevel::High.0);
    let keys: [&NSString; 2] =
        unsafe { [NSAccessibilityAnnouncementKey, NSAccessibilityPriorityKey] };
    let values: [&AnyObject; 2] = [text.as_ref(), priority.as_ref()];
    let info = NSDictionary::from_slices(&keys, &values);
    unsafe {
        NSAccessibilityPostNotificationWithUserInfo(
            application.as_ref(),
            NSAccessibilityAnnouncementRequestedNotification,
            Some(&info),
        );
    }
}

/// Les écrans branchés, l'écran principal en premier.
fn screen_frames(mtm: MainThreadMarker) -> Vec<ScreenFrame> {
    NSScreen::screens(mtm)
        .iter()
        .map(|screen| ScreenFrame {
            id: screen_id(&screen),
            frame: rect(screen.frame()),
            visible: rect(screen.visibleFrame()),
        })
        .collect()
}

/// Le numéro d'écran de macOS (`NSScreenNumber`) ; 0 s'il manque (un seul écran sans numéro reste repérable).
fn screen_id(screen: &NSScreen) -> ScreenId {
    let number = screen
        .deviceDescription()
        .objectForKey(ns_string!("NSScreenNumber"))
        .and_then(|value| value.downcast::<NSNumber>().ok())
        .map_or(0, |number| number.unsignedIntValue());
    ScreenId(number)
}

fn new_panel(mtm: MainThreadMarker, texts: &Texts) -> Retained<NSPanel> {
    let size = panel_size(Shape::Bars);
    let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(size.width, size.height));
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        frame,
        NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    unsafe { panel.setReleasedWhenClosed(false) };
    panel.setBecomesKeyOnlyIfNeeded(true);
    panel.setFloatingPanel(true);
    panel.setLevel(NSFloatingWindowLevel);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary,
    );
    panel.setMovable(false);
    panel.setMovableByWindowBackground(false);
    panel.setHidesOnDeactivate(false);
    panel.setAnimationBehavior(NSWindowAnimationBehavior::None);
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(true);
    let name = NSString::from_str(texts.get(TextKey::ListeningPanel));
    panel.setTitle(&name);
    panel.setAccessibilityLabel(Some(&name));
    panel.setAccessibilityIdentifier(Some(&NSString::from_str(
        accessibility_ids::LISTENING_PANEL,
    )));
    panel
}

fn new_background(mtm: MainThreadMarker) -> Retained<NSVisualEffectView> {
    let background = NSVisualEffectView::new(mtm);
    background.setMaterial(NSVisualEffectMaterial::HUDWindow);
    background.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
    background.setState(NSVisualEffectState::Active);
    background.setWantsLayer(true);
    if let Some(layer) = background.layer() {
        // Coins arrondis à la moitié de la hauteur, posés à chaque placement (`place`).
        layer.setMasksToBounds(true);
    }
    background
}

fn new_box(mtm: MainThreadMarker, color: &NSColor, radius: f64) -> Retained<NSBox> {
    let shape = NSBox::new(mtm);
    shape.setBoxType(NSBoxType::Custom);
    shape.setTitlePosition(NSTitlePosition::NoTitle);
    shape.setBorderWidth(0.0);
    shape.setCornerRadius(radius);
    shape.setFillColor(color);
    shape.setContentViewMargins(NSSize::new(0.0, 0.0));
    shape
}

fn new_level(mtm: MainThreadMarker, texts: &Texts) -> Retained<NSView> {
    let level = NSView::new(mtm);
    level.setAccessibilityElement(true);
    level.setAccessibilityRole(Some(unsafe { NSAccessibilityLevelIndicatorRole }));
    level.setAccessibilityLabel(Some(&NSString::from_str(texts.get(TextKey::MicLevel))));
    level.setAccessibilityIdentifier(Some(&NSString::from_str(accessibility_ids::MIC_LEVEL)));
    unsafe {
        level.setAccessibilityMinValue(Some(&NSNumber::new_f64(0.0)));
        level.setAccessibilityMaxValue(Some(&NSNumber::new_f64(1.0)));
    }
    level
}

fn new_progress(mtm: MainThreadMarker) -> Retained<NSProgressIndicator> {
    let progress = NSProgressIndicator::new(mtm);
    progress.setStyle(NSProgressIndicatorStyle::Spinning);
    progress.setControlSize(NSControlSize::Small);
    progress.setIndeterminate(true);
    progress.setDisplayedWhenStopped(false);
    progress.setAccessibilityElement(false);
    progress
}

fn new_warning(mtm: MainThreadMarker) -> Retained<NSImageView> {
    let warning = NSImageView::new(mtm);
    if let Some(image) = NSImage::imageWithSystemSymbolName_accessibilityDescription(
        &NSString::from_str(WARNING_SYMBOL),
        None,
    ) {
        warning.setImage(Some(&image));
    }
    warning.setContentTintColor(Some(&NSColor::systemOrangeColor()));
    warning.setAccessibilityElement(false);
    warning
}

fn new_text(mtm: MainThreadMarker) -> Retained<NSTextField> {
    let text = NSTextField::labelWithString(ns_string!(""), mtm);
    text.setFont(Some(&NSFont::systemFontOfSize(TEXT_SIZE)));
    text.setTextColor(Some(&NSColor::labelColor()));
    text.setLineBreakMode(NSLineBreakMode::ByWordWrapping);
    text.setMaximumNumberOfLines(2);
    text.setPreferredMaxLayoutWidth(panel_layout::LINE_WIDTH);
    text.setSelectable(false);
    text.setEditable(false);
    text
}

/// Rectangle d'AppKit d'un rectangle de la mise en page.
pub(crate) const fn ns_rect(frame: Rect) -> NSRect {
    NSRect::new(
        NSPoint::new(frame.x, frame.y),
        NSSize::new(frame.width, frame.height),
    )
}

/// Rectangle de la mise en page d'un rectangle d'AppKit.
pub(crate) const fn rect(frame: NSRect) -> Rect {
    Rect {
        x: frame.origin.x,
        y: frame.origin.y,
        width: frame.size.width,
        height: frame.size.height,
    }
}
