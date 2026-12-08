//! Un bouton (ou un menu local) toujours dans la boucle de tabulation, quel que soit le réglage « Navigation au clavier »
//! de macOS (par défaut, Tab saute les boutons, les cases et les menus locaux : mesuré sur macOS 26). Comme le contrôle
//! « Raccourci » (`ShortcutControl`) : la fenêtre se parcourt entièrement au clavier, dans l'ordre de sa boucle
//! explicite (`reglages.agir-sur-une-autorisation.au-clavier`).
// exception: unsafe_code — sous-classes Objective-C de NSButton et NSPopUpButton (define_class!) — revoir: 2027-03-01
#![expect(unsafe_code, reason = "sous-classes Objective-C d'AppKit")]

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSButton, NSControl, NSPopUpButton, NSResponder, NSView};
use objc2_foundation::NSRect;

define_class!(
    /// Un bouton, une case à cocher : dans la boucle de tabulation.
    #[unsafe(super(NSButton, NSControl, NSView, NSResponder, objc2::runtime::NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MaloreanVoxTabbableButton"]
    #[derive(Debug)]
    pub struct TabbableButton;

    impl TabbableButton {
        #[unsafe(method(canBecomeKeyView))]
        fn can_become_key_view(&self) -> bool {
            !self.isHidden() && self.isEnabled()
        }
    }
);

impl TabbableButton {
    /// Un bouton vide ; l'appelant en pose le titre, le style et le type.
    #[must_use]
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), initWithFrame: NSRect::ZERO] }
    }
}

define_class!(
    /// Un menu local : dans la boucle de tabulation.
    #[unsafe(super(NSPopUpButton, NSButton, NSControl, NSView, NSResponder, objc2::runtime::NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MaloreanVoxTabbablePopUpButton"]
    #[derive(Debug)]
    pub struct TabbablePopUpButton;

    impl TabbablePopUpButton {
        #[unsafe(method(canBecomeKeyView))]
        fn can_become_key_view(&self) -> bool {
            !self.isHidden() && self.isEnabled()
        }
    }
);

impl TabbablePopUpButton {
    /// Un menu local de cadre `frame`, sans titre qui descend.
    #[must_use]
    pub fn new(mtm: MainThreadMarker, frame: NSRect) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), initWithFrame: frame, pullsDown: false] }
    }
}
