//! Mise en page du panneau d'écoute, en fonctions pures (doc/changes/dictee/ui-plan.md, « Taille et place ») :
//! taille de la capsule, place sur l'écran, hauteur des barres du niveau du micro, place de chaque élément.
//! Coordonnées d'AppKit : origine en bas à gauche, en points.

use domain::dictation::MicLevel;

/// Largeur du panneau en démarrage et en écoute, et largeur minimale pour un texte.
pub const BARS_WIDTH: f64 = 168.0;
/// Largeur maximale du panneau.
pub const MAX_WIDTH: f64 = 520.0;
/// Hauteur du panneau pour une ligne.
pub const ONE_LINE_HEIGHT: f64 = 40.0;
/// Hauteur du panneau pour deux lignes de texte.
pub const TWO_LINES_HEIGHT: f64 = 58.0;
/// Place prise autour du texte : marges de 16 pt, pictogramme de 16 pt, écart de 8 pt.
pub const TEXT_CHROME: f64 = 56.0;
/// Largeur d'une ligne de texte quand le texte passe sur deux lignes.
pub const LINE_WIDTH: f64 = MAX_WIDTH - TEXT_CHROME;
/// Écart entre le bas du panneau et le bas de la zone visible de l'écran (au-dessus du Dock).
pub const BOTTOM_MARGIN: f64 = 56.0;
/// Nombre de barres du niveau du micro.
pub const BAR_COUNT: usize = 12;
/// Profil fixe des barres (maquettes).
pub const BAR_PROFILE: [f64; BAR_COUNT] = [
    0.45, 0.7, 0.95, 0.65, 1.0, 0.8, 0.55, 0.9, 0.75, 1.0, 0.6, 0.4,
];

const BAR_COUNT_F: f64 = 12.0;
const BAR_MIN_HEIGHT: f64 = 4.0;
const BAR_RANGE: f64 = 16.0;
const BAR_GAIN: f64 = 1.6;
const BAR_WIDTH: f64 = 3.0;
const BAR_GAP: f64 = 3.0;
const INDICATOR_SIZE: f64 = 10.0;
const INDICATOR_GAP: f64 = 12.0;
const GLYPH_SIZE: f64 = 16.0;
const GLYPH_GAP: f64 = 8.0;
/// Marge au-dessus et au-dessous du texte (deux lignes de 18 pt + 2 × 11 pt = 58 pt).
const TEXT_MARGIN: f64 = 11.0;

/// Une taille.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    /// Largeur.
    pub width: f64,
    /// Hauteur.
    pub height: f64,
}

/// Un rectangle : coin bas gauche et taille.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    /// Abscisse du coin bas gauche.
    pub x: f64,
    /// Ordonnée du coin bas gauche.
    pub y: f64,
    /// Largeur.
    pub width: f64,
    /// Hauteur.
    pub height: f64,
}

/// L'identifiant d'un écran (numéro d'écran de macOS).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenId(pub u32);

/// Un écran branché : son cadre et sa zone visible (sans la barre des menus ni le Dock).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenFrame {
    /// Identifiant de l'écran.
    pub id: ScreenId,
    /// Cadre entier.
    pub frame: Rect,
    /// Zone visible.
    pub visible: Rect,
}

/// La place du panneau : l'écran choisi (gardé jusqu'à la disparition du panneau) et le cadre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    /// Écran choisi.
    pub screen: ScreenId,
    /// Cadre du panneau.
    pub frame: Rect,
}

/// Ce que contient le panneau, pour sa taille.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// Démarrage et écoute : voyant (ou sa place) et barres.
    Bars,
    /// Préparation de la langue et message : pictogramme et texte, dont la largeur mesurée sur une ligne.
    Text {
        /// Largeur du texte sur une seule ligne, mesurée.
        text_width: f64,
    },
}

/// Place du pictogramme et du texte dans le panneau.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextLayout {
    /// Pictogramme (indicateur de chargement ou avertissement).
    pub glyph: Rect,
    /// Texte.
    pub text: Rect,
}

/// La taille du panneau pour ce contenu.
#[must_use]
pub fn panel_size(shape: Shape) -> Size {
    match shape {
        Shape::Bars => Size {
            width: BARS_WIDTH,
            height: ONE_LINE_HEIGHT,
        },
        Shape::Text { text_width } => {
            let width = text_width.ceil() + TEXT_CHROME;
            if width > MAX_WIDTH {
                Size {
                    width: MAX_WIDTH,
                    height: TWO_LINES_HEIGHT,
                }
            } else {
                Size {
                    width: width.max(BARS_WIDTH),
                    height: ONE_LINE_HEIGHT,
                }
            }
        }
    }
}

/// La place du panneau de taille `size`. Écran : `kept` s'il est encore branché ; sinon, si rien n'est gardé, celui
/// qui contient la plus grande part de `front_window` (fenêtre de l'application au premier plan) ; à défaut, l'écran
/// principal (le premier de `screens`). Centré horizontalement sur l'écran entier (un Dock sur un côté ne le décale
/// pas : en plein écran il n'est pas là), puis ramené dans la zone visible si elle est trop étroite ; bas à
/// `BOTTOM_MARGIN` du bas de la zone visible. `None` sans aucun écran.
#[must_use]
pub fn panel_frame(
    screens: &[ScreenFrame],
    kept: Option<ScreenId>,
    front_window: Option<Rect>,
    size: Size,
) -> Option<Placement> {
    let main = screens.first()?;
    let screen = match kept {
        Some(id) => screens.iter().find(|screen| screen.id == id),
        None => front_window.and_then(|window| screen_of(screens, window)),
    }
    .unwrap_or(main);
    let visible = screen.visible;
    let centered = screen.frame.x + (screen.frame.width - size.width) / 2.0;
    let rightmost = visible.x + visible.width - size.width;
    Some(Placement {
        screen: screen.id,
        frame: Rect {
            x: centered.min(rightmost).max(visible.x),
            y: visible.y + BOTTOM_MARGIN,
            width: size.width,
            height: size.height,
        },
    })
}

/// L'écran qui contient la plus grande part de `window` ; `None` si aucun n'en contient.
fn screen_of(screens: &[ScreenFrame], window: Rect) -> Option<&ScreenFrame> {
    screens
        .iter()
        .map(|screen| (screen, overlap(screen.frame, window)))
        .filter(|(_, area)| *area > 0.0)
        .max_by(|(_, a), (_, b)| a.total_cmp(b))
        .map(|(screen, _)| screen)
}

/// L'aire commune à deux rectangles.
fn overlap(a: Rect, b: Rect) -> f64 {
    let width = (a.x + a.width).min(b.x + b.width) - a.x.max(b.x);
    let height = (a.y + a.height).min(b.y + b.height) - a.y.max(b.y);
    width.max(0.0) * height.max(0.0)
}

/// Hauteur de chaque barre pour ce niveau du micro : 4 + 16 × min(1, niveau × k × 1,6), arrondie au demi-point.
#[must_use]
pub fn bar_heights(level: MicLevel) -> [f64; BAR_COUNT] {
    let level = f64::from(level.value());
    BAR_PROFILE.map(|k| {
        let height = BAR_MIN_HEIGHT + BAR_RANGE * (level * k * BAR_GAIN).min(1.0);
        (height * 2.0).round() / 2.0
    })
}

/// Place du voyant (réservée en démarrage) dans un panneau de démarrage ou d'écoute.
#[must_use]
pub fn indicator_frame() -> Rect {
    Rect {
        x: bars_content_start(),
        y: (ONE_LINE_HEIGHT - INDICATOR_SIZE) / 2.0,
        width: INDICATOR_SIZE,
        height: INDICATOR_SIZE,
    }
}

/// Place de chaque barre pour ce niveau du micro.
#[must_use]
pub fn bar_frames(level: MicLevel) -> [Rect; BAR_COUNT] {
    let first = bars_content_start() + INDICATOR_SIZE + INDICATOR_GAP;
    let mut index: f64 = 0.0;
    bar_heights(level).map(|height| {
        let frame = Rect {
            x: index.mul_add(BAR_WIDTH + BAR_GAP, first),
            y: (ONE_LINE_HEIGHT - height) / 2.0,
            width: BAR_WIDTH,
            height,
        };
        index += 1.0;
        frame
    })
}

/// Place du pictogramme et du texte dans un panneau de taille `size`, pour un texte mesuré à `text_width` sur une
/// ligne : contenu centré ; sur deux lignes, texte de `LINE_WIDTH`.
#[must_use]
pub fn text_layout(size: Size, text_width: f64) -> TextLayout {
    let text_width = text_width.ceil().min(LINE_WIDTH);
    let start = (size.width - (GLYPH_SIZE + GLYPH_GAP + text_width)) / 2.0;
    TextLayout {
        glyph: Rect {
            x: start,
            y: (size.height - GLYPH_SIZE) / 2.0,
            width: GLYPH_SIZE,
            height: GLYPH_SIZE,
        },
        text: Rect {
            x: start + GLYPH_SIZE + GLYPH_GAP,
            y: TEXT_MARGIN,
            width: text_width,
            height: size.height - 2.0 * TEXT_MARGIN,
        },
    }
}

/// Abscisse du début du contenu de démarrage et d'écoute (voyant, écart, barres), centré.
fn bars_content_start() -> f64 {
    let bars = BAR_WIDTH.mul_add(BAR_COUNT_F, BAR_GAP * (BAR_COUNT_F - 1.0));
    (BARS_WIDTH - (INDICATOR_SIZE + INDICATOR_GAP + bars)) / 2.0
}

/// Un cadre mesuré depuis le coin haut gauche de l'écran principal (liste des fenêtres de macOS), en coordonnées
/// d'AppKit (depuis le coin bas gauche), pour un écran principal de hauteur `main_height`.
#[must_use]
pub fn from_top_left(frame: Rect, main_height: f64) -> Rect {
    Rect {
        y: main_height - (frame.y + frame.height),
        ..frame
    }
}
