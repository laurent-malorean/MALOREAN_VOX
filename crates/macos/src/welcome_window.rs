//! `WelcomeWindow` : la fenêtre « Accueil », fenêtre ordinaire de taille fixe (contenu 560 × 460 pt). Elle montre la
//! vue décidée par le domaine (textes de `welcome_presentation`), poste chaque clic à la file de l'accueil avec le
//! bouton de la dernière vue montrée, et ne décide de rien d'autre. Elle jette les frappes simulées par l'écriture de
//! la dictée (elle n'a aucun champ de texte) et ferme sur ⌘W. Aucun bouton par défaut ; aucun focus à l'ouverture.
// exception: unsafe_code — appels d'AppKit par objc2 et sous-classe Objective-C de NSWindow (define_class!) — revoir: 2027-03-01
#![expect(unsafe_code, reason = "appels d'AppKit par objc2")]

use crate::accessibility_ids;
use crate::texts::{TextKey, Texts};
use crate::welcome_presentation::{
    Announcement, ButtonRow, FocusChange, WelcomeTexts, focus_after_show, is_close_key,
    is_dictation_keystroke, welcome_announcements, welcome_texts,
};
use application::welcome_requests::WelcomeRequests;
use domain::welcome::{RowState, WelcomeView};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityAnnouncementKey,
    NSAccessibilityAnnouncementRequestedNotification, NSAccessibilityPostNotification,
    NSAccessibilityPostNotificationWithUserInfo, NSAccessibilityPriorityKey,
    NSAccessibilityPriorityLevel, NSAccessibilityTitleChangedNotification,
    NSAccessibilityValueChangedNotification, NSApplication, NSBackingStoreType, NSBox, NSBoxType,
    NSButton, NSColor, NSEvent, NSEventModifierFlags, NSEventType, NSFont, NSFontWeightSemibold,
    NSImage, NSImageView, NSLineBreakMode, NSResponder, NSTextAlignment, NSTextField,
    NSTitlePosition, NSView, NSWindow, NSWindowStyleMask,
};
use objc2_core_graphics::{CGEvent, CGEventField};
use objc2_foundation::{NSDictionary, NSNumber, NSPoint, NSRect, NSSize, NSString};
use std::cell::Cell;

/// Largeur du contenu de la fenêtre.
pub const CONTENT_WIDTH: f64 = 560.0;
/// Hauteur du contenu de la fenêtre.
pub const CONTENT_HEIGHT: f64 = 460.0;
/// Marge extérieure.
const MARGIN: f64 = 20.0;
/// Largeur de l'en-tête, du groupe et de la conclusion.
const WIDE: f64 = 520.0;
/// Côté du pictogramme de l'application.
const ICON_SIDE: f64 = 64.0;
/// Hauteur du titre (une ligne de 20 pt).
const TITLE_HEIGHT: f64 = 24.0;
/// Écart entre deux blocs (en-tête, groupe).
const BLOCK_GAP: f64 = 16.0;
/// Écart entre le pictogramme et le titre.
const ICON_GAP: f64 = 12.0;
/// Marge interne du groupe, à gauche et à droite.
const GROUP_PADDING: f64 = 16.0;
/// Marge d'une ligne en haut et en bas.
const ROW_PADDING: f64 = 12.0;
/// Côté d'une pastille d'état.
const BADGE_SIDE: f64 = 16.0;
/// Écart entre la pastille et la colonne de texte.
const BADGE_GAP: f64 = 12.0;
/// Bord gauche de la colonne de texte.
const COLUMN_X: f64 = MARGIN + GROUP_PADDING + BADGE_SIDE + BADGE_GAP;
/// Largeur de la colonne de texte.
pub const COLUMN_WIDTH: f64 = 460.0;
/// Écart entre la phrase, l'encadré et le bouton.
const INNER_GAP: f64 = 8.0;
/// Hauteur minimale d'un bouton.
const BUTTON_MIN_HEIGHT: f64 = 24.0;
/// Marge interne de l'encadré.
const NOTICE_PADDING: f64 = 8.0;
/// Côté du pictogramme de l'encadré.
const NOTICE_ICON_SIDE: f64 = 12.0;
/// Écart entre le pictogramme de l'encadré et son texte.
const NOTICE_ICON_GAP: f64 = 4.0;
/// Hauteur réservée à la conclusion (deux lignes).
const CONCLUSION_HEIGHT: f64 = 32.0;
/// Corps des phrases, des boutons, de l'encadré et de la conclusion.
const TEXT_SIZE: f64 = 13.0;
/// Corps du titre.
const TITLE_SIZE: f64 = 20.0;

/// Les éléments d'une ligne d'autorisation.
#[derive(Debug)]
struct Row {
    badge: Retained<NSImageView>,
    sentence: Retained<NSTextField>,
    button: Retained<NSButton>,
}

/// L'encadré « Nouvelle version ».
#[derive(Debug)]
struct Notice {
    frame: Retained<NSBox>,
    icon: Retained<NSImageView>,
    text: Retained<NSTextField>,
}

/// Ce que garde la fenêtre.
#[derive(Debug)]
pub struct WelcomeIvars {
    texts: Texts,
    requests: WelcomeRequests,
    view: Cell<Option<WelcomeView>>,
    group: Retained<NSBox>,
    separator: Retained<NSBox>,
    title: Retained<NSTextField>,
    microphone: Row,
    accessibility: Row,
    notice: Notice,
    conclusion: Retained<NSTextField>,
}

define_class!(
    /// La fenêtre « Accueil ».
    #[unsafe(super(NSWindow, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MaloreanVoxWelcomeWindow"]
    #[ivars = WelcomeIvars]
    #[derive(Debug)]
    pub struct WelcomeWindow;

    impl WelcomeWindow {
        /// Les frappes de l'écriture de la dictée n'atteignent aucun bouton.
        #[unsafe(method(sendEvent:))]
        fn send_event(&self, event: &NSEvent) {
            if is_from_dictation(event) {
                return;
            }
            let _: () = unsafe { msg_send![super(self), sendEvent: event] };
        }

        /// ⌘W ferme ; aucun autre équivalent clavier, et jamais une frappe de la dictée.
        #[unsafe(method(performKeyEquivalent:))]
        fn perform_key_equivalent(&self, event: &NSEvent) -> bool {
            if is_from_dictation(event) {
                true
            } else if closes(event) {
                self.performClose(None);
                true
            } else {
                let handled: bool =
                    unsafe { msg_send![super(self), performKeyEquivalent: event] };
                handled
            }
        }

        #[unsafe(method(pressMicrophone:))]
        fn press_microphone(&self, _sender: Option<&AnyObject>) {
            self.pressed(ButtonRow::Microphone);
        }

        #[unsafe(method(pressAccessibility:))]
        fn press_accessibility(&self, _sender: Option<&AnyObject>) {
            self.pressed(ButtonRow::Accessibility);
        }
    }
);

impl WelcomeWindow {
    /// La fenêtre, cachée, aux textes de `texts` ; ses clics vont à `requests`.
    #[must_use]
    pub fn new(mtm: MainThreadMarker, texts: Texts, requests: WelcomeRequests) -> Retained<Self> {
        let ivars = WelcomeIvars {
            group: new_box(mtm, 10.0, &NSColor::quaternarySystemFillColor()),
            separator: new_box(mtm, 0.0, &NSColor::separatorColor()),
            title: new_title(mtm, &texts),
            microphone: new_row(
                mtm,
                accessibility_ids::WELCOME_MICROPHONE,
                accessibility_ids::WELCOME_MICROPHONE_BUTTON,
            ),
            accessibility: new_row(
                mtm,
                accessibility_ids::WELCOME_ACCESSIBILITY,
                accessibility_ids::WELCOME_ACCESSIBILITY_BUTTON,
            ),
            notice: new_notice(mtm),
            conclusion: new_label(mtm, accessibility_ids::WELCOME_CONCLUSION),
            texts,
            requests,
            view: Cell::new(None),
        };
        let this = Self::alloc(mtm).set_ivars(ivars);
        let frame = NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(CONTENT_WIDTH, CONTENT_HEIGHT),
        );
        let window: Retained<Self> = unsafe {
            msg_send![
                super(this),
                initWithContentRect: frame,
                styleMask: NSWindowStyleMask::Titled | NSWindowStyleMask::Closable,
                backing: NSBackingStoreType::Buffered,
                defer: false
            ]
        };
        window.build();
        window
    }

    /// Ouvre l'accueil : montre `view`, retire le focus, active l'application et met la fenêtre devant.
    pub fn open(&self, view: WelcomeView) {
        self.apply(&view);
        self.ivars().view.set(Some(view));
        // L'activation coopérative (`activate`) ne passe pas devant l'application active quand l'accueil s'ouvre sur
        // une demande de dictée refusée, faite depuis une autre application : seule la demande d'Apple qui ignore
        // les autres applications le fait encore.
        // exception: deprecated — activateIgnoringOtherApps, seule activation qui passe devant l'application active (activate échoue, vu au niveau 3) — revoir: 2027-03-01
        #[expect(
            deprecated,
            reason = "seule activation qui passe devant l'application active"
        )]
        NSApplication::sharedApplication(self.mtm()).activateIgnoringOtherApps(true);
        self.makeKeyAndOrderFront(None);
        // Montrée pour la première fois, la fenêtre se choisit un premier répondant et calcule sa boucle de
        // tabulation : l'un et l'autre sont remis ensuite.
        self.setInitialFirstResponder(None);
        self.link_key_views();
        self.makeFirstResponder(None);
    }

    /// Montre `view` si la fenêtre est visible, sinon rien. N'active pas l'application, ne ramène pas la fenêtre
    /// devant ; le focus ne quitte qu'un bouton masqué.
    pub fn show(&self, view: WelcomeView) {
        if !self.isVisible() {
            return;
        }
        let previous = self.ivars().view.get();
        match focus_after_show(self.focused_row(), &view) {
            FocusChange::Keep => {}
            FocusChange::Move(row) => {
                self.makeFirstResponder(Some(&self.row(row).button));
            }
            FocusChange::Clear => {
                self.makeFirstResponder(None);
            }
        }
        let titles = [ButtonRow::Microphone, ButtonRow::Accessibility]
            .map(|row| self.row(row).button.title().to_string());
        self.apply(&view);
        self.ivars().view.set(Some(view));
        for (row, title) in [ButtonRow::Microphone, ButtonRow::Accessibility]
            .into_iter()
            .zip(titles)
        {
            let button = &self.row(row).button;
            if !button.isHidden() && button.title().to_string() != title {
                notify(button, unsafe { NSAccessibilityTitleChangedNotification });
            }
        }
        for announcement in welcome_announcements(previous.as_ref(), &view) {
            let element = match announcement {
                Announcement::Microphone => &self.ivars().microphone.sentence,
                Announcement::Accessibility => &self.ivars().accessibility.sentence,
                Announcement::Conclusion => &self.ivars().conclusion,
            };
            notify(element, unsafe { NSAccessibilityValueChangedNotification });
            announce(self.mtm(), &element.stringValue());
        }
    }

    /// L'élément d'identifiant d'accessibilité `id`, s'il est dans la fenêtre (lu par les tests).
    #[must_use]
    pub fn element(&self, id: &str) -> Option<Retained<NSView>> {
        find(&*self.contentView()?, id)
    }

    fn build(&self) {
        let ivars = self.ivars();
        unsafe { self.setReleasedWhenClosed(false) };
        let title = NSString::from_str(ivars.texts.get(TextKey::WelcomeWindowTitle));
        self.setTitle(&title);
        self.setAccessibilityIdentifier(Some(&NSString::from_str(accessibility_ids::WELCOME)));
        self.setInitialFirstResponder(None);
        self.setAutorecalculatesKeyViewLoop(false);
        let Some(content) = self.contentView() else {
            return;
        };
        let icon = new_app_icon(self.mtm());
        icon.setFrame(rect(
            MARGIN + (WIDE - ICON_SIDE) / 2.0,
            MARGIN,
            ICON_SIDE,
            ICON_SIDE,
        ));
        content.addSubview(&icon);
        ivars.title.setFrame(rect(
            MARGIN,
            MARGIN + ICON_SIDE + ICON_GAP,
            WIDE,
            TITLE_HEIGHT,
        ));
        content.addSubview(&ivars.group);
        content.addSubview(&ivars.title);
        for row in [&ivars.microphone, &ivars.accessibility] {
            content.addSubview(&row.badge);
            content.addSubview(&row.sentence);
            if std::ptr::eq(row, &ivars.accessibility) {
                content.addSubview(&ivars.notice.frame);
                content.addSubview(&ivars.notice.icon);
                content.addSubview(&ivars.notice.text);
            }
            content.addSubview(&row.button);
        }
        content.addSubview(&ivars.separator);
        content.addSubview(&ivars.conclusion);
        ivars
            .conclusion
            .setFont(Some(&NSFont::systemFontOfSize_weight(TEXT_SIZE, unsafe {
                NSFontWeightSemibold
            })));
        ivars.conclusion.setFrame(rect(
            MARGIN,
            CONTENT_HEIGHT - MARGIN - CONCLUSION_HEIGHT,
            WIDE,
            CONCLUSION_HEIGHT,
        ));
        for (row, action) in [
            (&ivars.microphone, sel!(pressMicrophone:)),
            (&ivars.accessibility, sel!(pressAccessibility:)),
        ] {
            unsafe {
                row.button.setTarget(Some(self));
                row.button.setAction(Some(action));
            }
        }
        self.link_key_views();
        self.center();
    }

    /// Montre les textes de `view` et place chaque élément, du haut vers le bas.
    fn apply(&self, view: &WelcomeView) {
        let ivars = self.ivars();
        let shown: WelcomeTexts = welcome_texts(view, &ivars.texts);
        let group_top = MARGIN + ICON_SIDE + ICON_GAP + TITLE_HEIGHT + BLOCK_GAP;
        let mut top = group_top;
        top = place_row(
            &ivars.microphone,
            view.microphone.state,
            &shown.microphone,
            shown.microphone_button.as_deref(),
            None,
            top,
        );
        ivars.separator.setFrame(rect(
            MARGIN + GROUP_PADDING,
            top,
            WIDE - 2.0 * GROUP_PADDING,
            1.0,
        ));
        top += 1.0;
        top = place_row(
            &ivars.accessibility,
            view.accessibility.state,
            &shown.accessibility,
            shown.accessibility_button.as_deref(),
            Some((&ivars.notice, shown.new_version.as_deref())),
            top,
        );
        ivars
            .group
            .setFrame(rect(MARGIN, group_top, WIDE, top - group_top));
        match shown.conclusion {
            Some(conclusion) => {
                ivars
                    .conclusion
                    .setStringValue(&NSString::from_str(&conclusion));
                ivars.conclusion.setHidden(false);
            }
            None => {
                ivars.conclusion.setStringValue(&NSString::from_str(""));
                ivars.conclusion.setHidden(true);
            }
        }
    }

    /// Ordre de tabulation : bouton du micro, puis bouton de l'accessibilité (AppKit saute un bouton masqué).
    fn link_key_views(&self) {
        let ivars = self.ivars();
        unsafe {
            ivars
                .microphone
                .button
                .setNextKeyView(Some(&ivars.accessibility.button));
            ivars
                .accessibility
                .button
                .setNextKeyView(Some(&ivars.microphone.button));
        }
    }

    fn row(&self, row: ButtonRow) -> &Row {
        match row {
            ButtonRow::Microphone => &self.ivars().microphone,
            ButtonRow::Accessibility => &self.ivars().accessibility,
        }
    }

    /// La ligne dont le bouton a le focus, s'il y en a une.
    fn focused_row(&self) -> Option<ButtonRow> {
        let responder = self.firstResponder()?;
        [ButtonRow::Microphone, ButtonRow::Accessibility]
            .into_iter()
            .find(|row| {
                let button: &NSResponder = &self.row(*row).button;
                std::ptr::eq(&*responder, button)
            })
    }

    /// Un clic sur le bouton de `row` : la demande du bouton de la dernière vue montrée.
    fn pressed(&self, row: ButtonRow) {
        let ivars = self.ivars();
        if let Some(button) = ivars.view.get().and_then(|view| row.button(&view)) {
            ivars.requests.press(button);
        }
    }
}

/// Place une ligne à partir de `top` (mesuré depuis le haut du contenu) et rend le haut de la ligne suivante.
fn place_row(
    row: &Row,
    state: RowState,
    sentence: &str,
    button: Option<&str>,
    notice: Option<(&Notice, Option<&str>)>,
    top: f64,
) -> f64 {
    set_badge(&row.badge, state);
    row.sentence.setStringValue(&NSString::from_str(sentence));
    let mut y = top + ROW_PADDING;
    let height = wrapped_height(&row.sentence, COLUMN_WIDTH);
    row.badge.setFrame(rect(
        MARGIN + GROUP_PADDING,
        y + (line_height(&row.sentence) - BADGE_SIDE) / 2.0,
        BADGE_SIDE,
        BADGE_SIDE,
    ));
    row.sentence
        .setFrame(rect(COLUMN_X, y, COLUMN_WIDTH, height));
    y += height;
    if let Some((notice, text)) = notice {
        let shown = text.is_some();
        for view in [&*notice.frame as &NSView, &notice.icon, &notice.text] {
            view.setHidden(!shown);
        }
        if let Some(text) = text {
            notice.text.setStringValue(&NSString::from_str(text));
            let text_x = COLUMN_X + NOTICE_PADDING + NOTICE_ICON_SIDE + NOTICE_ICON_GAP;
            let text_width =
                COLUMN_WIDTH - 2.0 * NOTICE_PADDING - NOTICE_ICON_SIDE - NOTICE_ICON_GAP;
            let text_height = wrapped_height(&notice.text, text_width);
            y += INNER_GAP;
            let box_height = text_height + 2.0 * NOTICE_PADDING;
            notice
                .frame
                .setFrame(rect(COLUMN_X, y, COLUMN_WIDTH, box_height));
            notice.icon.setFrame(rect(
                COLUMN_X + NOTICE_PADDING,
                y + NOTICE_PADDING + (line_height(&notice.text) - NOTICE_ICON_SIDE) / 2.0,
                NOTICE_ICON_SIDE,
                NOTICE_ICON_SIDE,
            ));
            notice
                .text
                .setFrame(rect(text_x, y + NOTICE_PADDING, text_width, text_height));
            y += box_height;
        }
    }
    match button {
        Some(title) => {
            row.button.setTitle(&NSString::from_str(title));
            row.button.setHidden(false);
            let size = row.button.fittingSize();
            let height = size.height.max(BUTTON_MIN_HEIGHT);
            y += INNER_GAP;
            row.button.setFrame(rect(COLUMN_X, y, size.width, height));
            y += height;
        }
        None => row.button.setHidden(true),
    }
    y + ROW_PADDING
}

/// Un cadre mesuré depuis le haut du contenu, en coordonnées d'AppKit (origine en bas).
fn rect(x: f64, top: f64, width: f64, height: f64) -> NSRect {
    NSRect::new(
        NSPoint::new(x, CONTENT_HEIGHT - top - height),
        NSSize::new(width, height),
    )
}

/// La hauteur de `label` coupé par mots dans `width`.
fn wrapped_height(label: &NSTextField, width: f64) -> f64 {
    label.setPreferredMaxLayoutWidth(width);
    label.intrinsicContentSize().height.ceil()
}

/// La hauteur d'une ligne de la police de `label`.
fn line_height(label: &NSTextField) -> f64 {
    label.font().map_or(TEXT_SIZE, |font| {
        (font.ascender() - font.descender() + font.leading()).ceil()
    })
}

/// L'événement est une frappe tapée par l'écriture de la dictée (marquée par `vox-clavier`).
fn is_from_dictation(event: &NSEvent) -> bool {
    let kind = event.r#type();
    if kind != NSEventType::KeyDown && kind != NSEventType::KeyUp {
        return false;
    }
    event.CGEvent().is_some_and(|cg| {
        is_dictation_keystroke(CGEvent::integer_value_field(
            Some(&cg),
            CGEventField::EventSourceUserData,
        ))
    })
}

/// L'événement est ⌘W.
fn closes(event: &NSEvent) -> bool {
    if event.r#type() != NSEventType::KeyDown {
        return false;
    }
    let flags = event.modifierFlags();
    let others =
        NSEventModifierFlags::Shift | NSEventModifierFlags::Option | NSEventModifierFlags::Control;
    let characters = event
        .charactersIgnoringModifiers()
        .map(|characters| characters.to_string())
        .unwrap_or_default();
    is_close_key(
        &characters,
        flags.contains(NSEventModifierFlags::Command),
        flags.intersects(others),
    )
}

/// Pose la notification d'accessibilité `notification` sur `element`.
fn notify(element: &NSView, notification: &NSString) {
    unsafe { NSAccessibilityPostNotification(element.as_ref(), notification) };
}

/// Annonce `text` par VoiceOver, priorité moyenne : mise en file, n'interrompt pas.
fn announce(mtm: MainThreadMarker, text: &NSString) {
    let application = NSApplication::sharedApplication(mtm);
    let priority = NSNumber::new_isize(NSAccessibilityPriorityLevel::Medium.0);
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

fn find(view: &NSView, id: &str) -> Option<Retained<NSView>> {
    view.subviews().iter().find_map(|child| {
        if child
            .accessibilityIdentifier()
            .is_some_and(|child_id| child_id.to_string() == id)
        {
            Some(child)
        } else {
            find(&child, id)
        }
    })
}

/// Pastille d'état : coche verte (accordée) ou point d'exclamation orange (non accordée).
fn set_badge(badge: &NSImageView, state: RowState) {
    let (symbol, color) = match state {
        RowState::Granted => ("checkmark.circle.fill", NSColor::systemGreenColor()),
        RowState::NotGranted => ("exclamationmark.circle.fill", NSColor::systemOrangeColor()),
    };
    badge.setImage(
        NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &NSString::from_str(symbol),
            None,
        )
        .as_deref(),
    );
    badge.setContentTintColor(Some(&color));
}

fn new_box(mtm: MainThreadMarker, radius: f64, fill: &NSColor) -> Retained<NSBox> {
    let shape = NSBox::new(mtm);
    shape.setBoxType(NSBoxType::Custom);
    shape.setTitlePosition(NSTitlePosition::NoTitle);
    shape.setBorderWidth(0.0);
    shape.setCornerRadius(radius);
    shape.setFillColor(fill);
    shape.setContentViewMargins(NSSize::new(0.0, 0.0));
    shape.setAccessibilityElement(false);
    shape
}

fn new_label(mtm: MainThreadMarker, id: &str) -> Retained<NSTextField> {
    let label = NSTextField::wrappingLabelWithString(&NSString::from_str(""), mtm);
    label.setFont(Some(&NSFont::systemFontOfSize(TEXT_SIZE)));
    label.setTextColor(Some(&NSColor::labelColor()));
    label.setLineBreakMode(NSLineBreakMode::ByWordWrapping);
    label.setSelectable(false);
    label.setEditable(false);
    label.setAccessibilityIdentifier(Some(&NSString::from_str(id)));
    label
}

fn new_title(mtm: MainThreadMarker, texts: &Texts) -> Retained<NSTextField> {
    let title =
        NSTextField::labelWithString(&NSString::from_str(texts.get(TextKey::WelcomeTitle)), mtm);
    title.setFont(Some(&NSFont::boldSystemFontOfSize(TITLE_SIZE)));
    title.setTextColor(Some(&NSColor::labelColor()));
    title.setAlignment(NSTextAlignment::Center);
    title.setAccessibilityIdentifier(Some(&NSString::from_str(accessibility_ids::WELCOME_TITLE)));
    title
}

fn new_row(mtm: MainThreadMarker, sentence_id: &str, button_id: &str) -> Row {
    let badge = NSImageView::new(mtm);
    badge.setAccessibilityElement(false);
    let button = NSButton::new(mtm);
    button.setBezelStyle(objc2_app_kit::NSBezelStyle::Push);
    button.setFont(Some(&NSFont::systemFontOfSize(TEXT_SIZE)));
    button.setKeyEquivalent(&NSString::from_str(""));
    button.setRefusesFirstResponder(false);
    button.setAccessibilityIdentifier(Some(&NSString::from_str(button_id)));
    Row {
        badge,
        sentence: new_label(mtm, sentence_id),
        button,
    }
}

fn new_notice(mtm: MainThreadMarker) -> Notice {
    let frame = new_box(mtm, 8.0, &NSColor::controlBackgroundColor());
    frame.setBorderWidth(1.0);
    frame.setBorderColor(&NSColor::separatorColor());
    let icon = NSImageView::new(mtm);
    icon.setImage(
        NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &NSString::from_str("exclamationmark.triangle.fill"),
            None,
        )
        .as_deref(),
    );
    icon.setContentTintColor(Some(&NSColor::systemOrangeColor()));
    icon.setAccessibilityElement(false);
    Notice {
        frame,
        icon,
        text: new_label(mtm, accessibility_ids::WELCOME_NEW_VERSION),
    }
}

fn new_app_icon(mtm: MainThreadMarker) -> Retained<NSImageView> {
    let icon = NSImageView::new(mtm);
    icon.setImage(
        NSApplication::sharedApplication(mtm)
            .applicationIconImage()
            .as_deref(),
    );
    icon.setAccessibilityElement(false);
    icon
}
