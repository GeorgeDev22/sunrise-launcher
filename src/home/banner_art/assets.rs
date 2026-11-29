//! The design layers' SVGs, served to `svg()` by `blocks::Assets`.

/// The bytes of the banner art file at `path`, if it is one.
pub(crate) fn asset(path: &str) -> Option<&'static [u8]> {
    Some(match path {
        "banners/grove/back-reeds.svg" => {
            &include_bytes!("../../../assets/media/banners/grove/back-reeds.svg")[..]
        }
        "banners/grove/cattail-heads.svg" => {
            &include_bytes!("../../../assets/media/banners/grove/cattail-heads.svg")[..]
        }
        "banners/grove/far-shore-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/grove/far-shore-middle.svg")[..]
        }
        "banners/grove/far-shore.svg" => {
            &include_bytes!("../../../assets/media/banners/grove/far-shore.svg")[..]
        }
        "banners/grove/glints.svg" => {
            &include_bytes!("../../../assets/media/banners/grove/glints.svg")[..]
        }
        "banners/grove/heron-wing.svg" => {
            &include_bytes!("../../../assets/media/banners/grove/heron-wing.svg")[..]
        }
        "banners/grove/heron.svg" => {
            &include_bytes!("../../../assets/media/banners/grove/heron.svg")[..]
        }
        "banners/grove/lily-pads.svg" => {
            &include_bytes!("../../../assets/media/banners/grove/lily-pads.svg")[..]
        }
        "banners/grove/moon.svg" => {
            &include_bytes!("../../../assets/media/banners/grove/moon.svg")[..]
        }
        "banners/grove/reed-light.svg" => {
            &include_bytes!("../../../assets/media/banners/grove/reed-light.svg")[..]
        }
        "banners/grove/reeds.svg" => {
            &include_bytes!("../../../assets/media/banners/grove/reeds.svg")[..]
        }
        "banners/grove/reflections.svg" => {
            &include_bytes!("../../../assets/media/banners/grove/reflections.svg")[..]
        }
        "banners/ember/bark-light.svg" => {
            &include_bytes!("../../../assets/media/banners/ember/bark-light.svg")[..]
        }
        "banners/ember/falling-leaves.svg" => {
            &include_bytes!("../../../assets/media/banners/ember/falling-leaves.svg")[..]
        }
        "banners/ember/hill-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/ember/hill-middle.svg")[..]
        }
        "banners/ember/hill.svg" => {
            &include_bytes!("../../../assets/media/banners/ember/hill.svg")[..]
        }
        "banners/ember/lantern-light.svg" => {
            &include_bytes!("../../../assets/media/banners/ember/lantern-light.svg")[..]
        }
        "banners/ember/leaves.svg" => {
            &include_bytes!("../../../assets/media/banners/ember/leaves.svg")[..]
        }
        "banners/ember/lit-leaves.svg" => {
            &include_bytes!("../../../assets/media/banners/ember/lit-leaves.svg")[..]
        }
        "banners/ember/shaded-leaves.svg" => {
            &include_bytes!("../../../assets/media/banners/ember/shaded-leaves.svg")[..]
        }
        "banners/ember/stars.svg" => {
            &include_bytes!("../../../assets/media/banners/ember/stars.svg")[..]
        }
        "banners/ember/trunks.svg" => {
            &include_bytes!("../../../assets/media/banners/ember/trunks.svg")[..]
        }
        "banners/sunrise/stars-dim.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/stars-dim.svg")[..]
        }
        "banners/sunrise/stars-dim-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/stars-dim-middle.svg")[..]
        }
        "banners/sunrise/stars.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/stars.svg")[..]
        }
        "banners/sunrise/stars-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/stars-middle.svg")[..]
        }
        "banners/sunrise/sparkles.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/sparkles.svg")[..]
        }
        "banners/sunrise/sparkles-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/sparkles-middle.svg")[..]
        }
        "banners/sunrise/moon.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/moon.svg")[..]
        }
        "banners/sunrise/cloud-streaks.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/cloud-streaks.svg")[..]
        }
        "banners/sunrise/meteor.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/meteor.svg")[..]
        }
        "banners/sunrise/far-tableland.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/far-tableland.svg")[..]
        }
        "banners/sunrise/far-tableland-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/far-tableland-middle.svg")[..]
        }
        "banners/sunrise/buttes.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/buttes.svg")[..]
        }
        "banners/sunrise/butte-strata.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/butte-strata.svg")[..]
        }
        "banners/sunrise/butte-rim.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/butte-rim.svg")[..]
        }
        "banners/sunrise/near-rock.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/near-rock.svg")[..]
        }
        "banners/sunrise/near-strata.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/near-strata.svg")[..]
        }
        "banners/sunrise/rim-light.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/rim-light.svg")[..]
        }
        "banners/sunrise/junipers.svg" => {
            &include_bytes!("../../../assets/media/banners/sunrise/junipers.svg")[..]
        }
        "banners/midnight/stars.svg" => {
            &include_bytes!("../../../assets/media/banners/midnight/stars.svg")[..]
        }
        "banners/midnight/stars-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/midnight/stars-middle.svg")[..]
        }
        "banners/midnight/moon.svg" => {
            &include_bytes!("../../../assets/media/banners/midnight/moon.svg")[..]
        }
        "banners/midnight/moon-bite.svg" => {
            &include_bytes!("../../../assets/media/banners/midnight/moon-bite.svg")[..]
        }
        "banners/midnight/far-towers.svg" => {
            &include_bytes!("../../../assets/media/banners/midnight/far-towers.svg")[..]
        }
        "banners/midnight/far-towers-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/midnight/far-towers-middle.svg")[..]
        }
        "banners/midnight/far-windows.svg" => {
            &include_bytes!("../../../assets/media/banners/midnight/far-windows.svg")[..]
        }
        "banners/midnight/near-towers.svg" => {
            &include_bytes!("../../../assets/media/banners/midnight/near-towers.svg")[..]
        }
        "banners/midnight/near-towers-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/midnight/near-towers-middle.svg")[..]
        }
        "banners/midnight/near-windows.svg" => {
            &include_bytes!("../../../assets/media/banners/midnight/near-windows.svg")[..]
        }
        "banners/amethyst/stars.svg" => {
            &include_bytes!("../../../assets/media/banners/amethyst/stars.svg")[..]
        }
        "banners/amethyst/stars-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/amethyst/stars-middle.svg")[..]
        }
        "banners/amethyst/aurora-violet.svg" => {
            &include_bytes!("../../../assets/media/banners/amethyst/aurora-violet.svg")[..]
        }
        "banners/amethyst/aurora-blue.svg" => {
            &include_bytes!("../../../assets/media/banners/amethyst/aurora-blue.svg")[..]
        }
        "banners/amethyst/far-crystals.svg" => {
            &include_bytes!("../../../assets/media/banners/amethyst/far-crystals.svg")[..]
        }
        "banners/amethyst/far-crystals-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/amethyst/far-crystals-middle.svg")[..]
        }
        "banners/amethyst/crystals.svg" => {
            &include_bytes!("../../../assets/media/banners/amethyst/crystals.svg")[..]
        }
        "banners/amethyst/facets.svg" => {
            &include_bytes!("../../../assets/media/banners/amethyst/facets.svg")[..]
        }
        "banners/amethyst/glints.svg" => {
            &include_bytes!("../../../assets/media/banners/amethyst/glints.svg")[..]
        }
        "banners/graphite/stars.svg" => {
            &include_bytes!("../../../assets/media/banners/graphite/stars.svg")[..]
        }
        "banners/graphite/far-range.svg" => {
            &include_bytes!("../../../assets/media/banners/graphite/far-range.svg")[..]
        }
        "banners/graphite/far-range-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/graphite/far-range-middle.svg")[..]
        }
        "banners/graphite/far-snow.svg" => {
            &include_bytes!("../../../assets/media/banners/graphite/far-snow.svg")[..]
        }
        "banners/graphite/mist.svg" => {
            &include_bytes!("../../../assets/media/banners/graphite/mist.svg")[..]
        }
        "banners/graphite/mist-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/graphite/mist-middle.svg")[..]
        }
        "banners/graphite/main-range.svg" => {
            &include_bytes!("../../../assets/media/banners/graphite/main-range.svg")[..]
        }
        "banners/graphite/lit-faces.svg" => {
            &include_bytes!("../../../assets/media/banners/graphite/lit-faces.svg")[..]
        }
        "banners/graphite/shaded-snow.svg" => {
            &include_bytes!("../../../assets/media/banners/graphite/shaded-snow.svg")[..]
        }
        "banners/graphite/snow.svg" => {
            &include_bytes!("../../../assets/media/banners/graphite/snow.svg")[..]
        }
        "banners/graphite/ridge-light.svg" => {
            &include_bytes!("../../../assets/media/banners/graphite/ridge-light.svg")[..]
        }
        "banners/graphite/low-cloud.svg" => {
            &include_bytes!("../../../assets/media/banners/graphite/low-cloud.svg")[..]
        }
        "banners/graphite/foothills.svg" => {
            &include_bytes!("../../../assets/media/banners/graphite/foothills.svg")[..]
        }
        "banners/graphite/foothill-rim.svg" => {
            &include_bytes!("../../../assets/media/banners/graphite/foothill-rim.svg")[..]
        }
        "banners/graphite/rain-cloud.svg" => {
            &include_bytes!("../../../assets/media/banners/graphite/rain-cloud.svg")[..]
        }
        "banners/graphite/cloud-light.svg" => {
            &include_bytes!("../../../assets/media/banners/graphite/cloud-light.svg")[..]
        }
        "banners/graphite/rain.svg" => {
            &include_bytes!("../../../assets/media/banners/graphite/rain.svg")[..]
        }
        "banners/parchment/sun.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/sun.svg")[..]
        }
        "banners/parchment/sun-outline.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/sun-outline.svg")[..]
        }
        "banners/parchment/rays.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/rays.svg")[..]
        }
        "banners/parchment/birds.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/birds.svg")[..]
        }
        "banners/parchment/far-hill.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/far-hill.svg")[..]
        }
        "banners/parchment/far-hill-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/far-hill-middle.svg")[..]
        }
        "banners/parchment/far-hill-outline.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/far-hill-outline.svg")[..]
        }
        "banners/parchment/far-hill-outline-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/far-hill-outline-middle.svg")[..]
        }
        "banners/parchment/trunks.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/trunks.svg")[..]
        }
        "banners/parchment/trunks-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/trunks-middle.svg")[..]
        }
        "banners/parchment/crowns.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/crowns.svg")[..]
        }
        "banners/parchment/crowns-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/crowns-middle.svg")[..]
        }
        "banners/parchment/crowns-outline.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/crowns-outline.svg")[..]
        }
        "banners/parchment/crowns-outline-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/crowns-outline-middle.svg")[..]
        }
        "banners/parchment/near-hill.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/near-hill.svg")[..]
        }
        "banners/parchment/near-hill-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/near-hill-middle.svg")[..]
        }
        "banners/parchment/near-hill-outline.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/near-hill-outline.svg")[..]
        }
        "banners/parchment/near-hill-outline-middle.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/near-hill-outline-middle.svg")
                [..]
        }
        "banners/parchment/hatching.svg" => {
            &include_bytes!("../../../assets/media/banners/parchment/hatching.svg")[..]
        }
        _ => return None,
    })
}
