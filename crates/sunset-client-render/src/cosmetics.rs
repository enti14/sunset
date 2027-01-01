//! Sunset's built-in pixel cosmetics: capes and wings the local player can wear from
//! Options > Skin Customization (`own_skin::CosmeticChoice`). Only this game draws them; other
//! players see the server's cape. Each PNG is a 64x32 cape texture (`tools/make_cosmetics.py`):
//! the cape box at (0,0) and the elytra wing box at (22,0) share one picture, so a cape design
//! also paints the matching wings an elytra shows. The atlas carries them as
//! `sunset/cosmetics/<id>`.

/// What a cosmetic covers on the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Cape,
    Wings,
}

/// One built-in cosmetic: its id, the lang key of its name, what it is and its PNG.
pub struct Cosmetic {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: Kind,
    pub png: &'static [u8],
}

macro_rules! cosmetic {
    ($id:literal, $name:literal, $kind:ident) => {
        Cosmetic {
            id: $id,
            name: $name,
            kind: Kind::$kind,
            png: include_bytes!(concat!(
                "../../sunset-client/assets/sunset/textures/cosmetics/",
                $id,
                ".png"
            )),
        }
    };
}

/// Every built-in cosmetic; the order is the order of the Skin Customization buttons.
pub const ALL: &[Cosmetic] = &[
    cosmetic!("ember", "sunset.cosmetic.ember", Cape),
    cosmetic!("dusk", "sunset.cosmetic.dusk", Cape),
    cosmetic!("golden", "sunset.cosmetic.golden", Cape),
    cosmetic!("midnight", "sunset.cosmetic.midnight", Cape),
    cosmetic!("aurora", "sunset.cosmetic.aurora", Cape),
    cosmetic!("ocean", "sunset.cosmetic.ocean", Cape),
    cosmetic!("phoenix", "sunset.cosmetic.phoenix", Wings),
    cosmetic!("starlight", "sunset.cosmetic.starlight", Wings),
    cosmetic!("sunflare", "sunset.cosmetic.sunflare", Wings),
    cosmetic!("twilight", "sunset.cosmetic.twilight", Wings),
    cosmetic!("frost", "sunset.cosmetic.frost", Wings),
    cosmetic!("sakura", "sunset.cosmetic.sakura", Wings),
];

/// The cosmetic with this id, if there is one.
pub fn find(id: &str) -> Option<&'static Cosmetic> {
    ALL.iter().find(|c| c.id == id)
}

/// The atlas sprite name of the cosmetic with this id; `None` for an unknown id.
pub fn location(id: &str) -> Option<String> {
    find(id).map(|c| format!("sunset/cosmetics/{}", c.id))
}

/// The built-in cosmetics as the HUD atlas takes images: `(name, width, height, RGBA)`.
pub fn images() -> impl Iterator<Item = (String, u32, u32, Vec<u8>)> {
    ALL.iter().map(|c| {
        let (width, height, rgba) =
            crate::hud::decode_bytes(c.png).expect("Sunset's cosmetics are PNG images");
        (format!("sunset/cosmetics/{}", c.id), width, height, rgba)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cosmetic_is_a_64x32_cape_texture_with_art_in_its_own_box() {
        assert_eq!(ALL.len(), 12);
        for c in ALL {
            let (width, height, rgba) = crate::hud::decode_bytes(c.png).unwrap();
            assert_eq!((width, height), (64, 32), "{}", c.id);
            let opaque = |x: u32, y: u32| rgba[((y * 64 + x) * 4 + 3) as usize] != 0;
            let art = match c.kind {
                // the cape's visible back face
                Kind::Cape => (1..11).any(|x| (1..17).any(|y| opaque(x, y))),
                // the elytra's wing face
                Kind::Wings => (24..34).any(|x| (2..22).any(|y| opaque(x, y))),
            };
            assert!(art, "{} has no art in its box", c.id);
            if c.kind == Kind::Wings {
                // wings alone: no cape face, or the cape would show under the wings
                assert!(!(1..11).any(|x| (1..17).any(|y| opaque(x, y))), "{}", c.id);
            }
        }
    }

    #[test]
    fn a_location_names_only_a_known_cosmetic() {
        assert_eq!(
            location("ember").as_deref(),
            Some("sunset/cosmetics/ember")
        );
        assert_eq!(location("nope"), None);
        assert_eq!(
            find("phoenix").map(|c| c.kind),
            Some(Kind::Wings)
        );
        assert!(images().any(|(name, w, h, _)| name == "sunset/cosmetics/ember" && (w, h) == (64, 32)));
    }
}
