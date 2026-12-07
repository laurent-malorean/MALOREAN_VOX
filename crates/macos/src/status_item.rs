//! `StatusIcon` : l'icône de la barre des menus, et `StatusMenu` : son menu, réduit ici à son premier élément
//! (« Démarrer la dictée » / « Arrêter la dictée »). L'aspect et le libellé viennent de `IconLook`, d'après l'état de
//! l'icône décidé par le domaine ; l'élément envoie « démarrer » ou « arrêter » d'après le libellé affiché.
// exception: unsafe_code — appels d'AppKit par objc2 et classe Objective-C de la cible du menu (define_class!)
#![expect(unsafe_code, reason = "appels d'AppKit par objc2")]

use crate::accessibility_ids;
use crate::presentation::{IconLook, MenuAction};
use crate::texts::Texts;
use application::dictation_requests::DictationRequests;
use domain::dictation::IconState;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAccessibility, NSFontWeightRegular, NSImage, NSImageScaling, NSImageSymbolConfiguration,
    NSImageSymbolScale, NSMenu, NSMenuItem, NSSquareStatusItemLength, NSStatusBar, NSStatusItem,
    NSUserInterfaceItemIdentification,
};
use objc2_foundation::{NSString, ns_string};
use std::cell::Cell;

/// Taille du symbole de l'icône, en points.
const SYMBOL_SIZE: f64 = 15.0;

/// Ce que garde la cible de l'élément du menu.
#[derive(Debug)]
pub struct MenuTargetState {
    requests: DictationRequests,
    action: Cell<MenuAction>,
}

define_class!(
    /// La cible de l'élément du menu : envoie la demande qui correspond au libellé affiché.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MaloreanVoxMenuTarget"]
    #[ivars = MenuTargetState]
    #[derive(Debug)]
    pub struct MenuTarget;

    impl MenuTarget {
        /// L'élément du menu a été choisi.
        #[unsafe(method(choose:))]
        fn choose(&self, _sender: Option<&AnyObject>) {
            let state = self.ivars();
            state.action.get().send(&state.requests);
        }
    }
);

impl MenuTarget {
    fn new(mtm: MainThreadMarker, requests: DictationRequests) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(MenuTargetState {
            requests,
            action: Cell::new(MenuAction::Start),
        });
        unsafe { msg_send![super(this), init] }
    }
}

/// L'icône de la barre des menus et son menu. Vit sur le fil principal ; l'icône disparaît avec lui.
#[derive(Debug)]
pub struct StatusIcon {
    texts: Texts,
    item: Retained<NSStatusItem>,
    menu: Retained<NSMenu>,
    entry: Retained<NSMenuItem>,
    target: Retained<MenuTarget>,
}

impl StatusIcon {
    /// L'icône au repos, avec son menu, dont l'élément envoie ses demandes à `requests`.
    #[must_use]
    pub fn new(mtm: MainThreadMarker, texts: Texts, requests: DictationRequests) -> Self {
        let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSSquareStatusItemLength);
        let target = MenuTarget::new(mtm, requests);
        let entry = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                ns_string!(""),
                Some(sel!(choose:)),
                ns_string!(""),
            )
        };
        unsafe { entry.setTarget(Some(&target)) };
        entry.setIdentifier(Some(&NSString::from_str(accessibility_ids::MENU_DICTATE)));
        let menu = NSMenu::new(mtm);
        menu.setAutoenablesItems(false);
        menu.addItem(&entry);
        item.setMenu(Some(&menu));
        if let Some(button) = item.button(mtm) {
            button.setImageScaling(NSImageScaling::ScaleProportionallyDown);
            button.setAccessibilityIdentifier(Some(&NSString::from_str(
                accessibility_ids::STATUS_ICON,
            )));
        }
        let icon = Self {
            texts,
            item,
            menu,
            entry,
            target,
        };
        icon.show(IconState::Idle);
        icon
    }

    /// Change l'aspect de l'icône, sa description et le libellé du menu, même menu ouvert.
    pub fn show(&self, state: IconState) {
        let look = IconLook::of(state);
        let description = NSString::from_str(self.texts.get(look.description));
        if let Some(button) = self.item.button(self.target.mtm()) {
            button.setImage(symbol(look.symbol, &description).as_deref());
            button.setAccessibilityLabel(Some(&description));
        }
        self.entry
            .setTitle(&NSString::from_str(self.texts.get(look.menu_label)));
        self.target.ivars().action.set(look.menu_action);
    }

    /// Le menu de l'icône (lu par les tests).
    #[must_use]
    pub fn menu(&self) -> &NSMenu {
        &self.menu
    }

    /// L'icône (lue par les tests).
    #[must_use]
    pub fn item(&self) -> &NSStatusItem {
        &self.item
    }
}

impl Drop for StatusIcon {
    fn drop(&mut self) {
        NSStatusBar::systemStatusBar().removeStatusItem(&self.item);
    }
}

/// Le symbole système `name` en image modèle : 15 pt, graisse normale, échelle moyenne ; `None` s'il n'existe pas.
#[must_use]
pub fn symbol(name: &str, description: &NSString) -> Option<Retained<NSImage>> {
    let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(
        &NSString::from_str(name),
        Some(description),
    )?;
    let configuration = NSImageSymbolConfiguration::configurationWithPointSize_weight_scale(
        SYMBOL_SIZE,
        unsafe { NSFontWeightRegular },
        NSImageSymbolScale::Medium,
    );
    let image = image.imageWithSymbolConfiguration(&configuration)?;
    image.setTemplate(true);
    Some(image)
}
