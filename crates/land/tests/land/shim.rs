//! scripts/land with no program yet: it installs the land package alone from this version's tag, then runs it.
//! Every other case hands the shim its program (LAND_BIN); here a fake cargo records what it was asked.
use crate::world::{read, World};

pub fn the_shim_installs_the_land_package_alone() {
    let world = World::new("shim");
    world.fake("cargo");
    let (here, data, fake) = (world.at("here"), world.at("data"), world.at("fake"));
    std::fs::create_dir_all(&here).expect("here");
    std::fs::create_dir_all(&fake).expect("fake");
    let version = env!("CARGO_PKG_VERSION");

    let l = world
        .land(&here)
        .args(&["--version"])
        .env("LAND_BIN", "")
        .env("XDG_DATA_HOME", &data)
        .env("FAKE_DIR", &fake)
        .env("FAKE_LAND", env!("CARGO_BIN_EXE_land"))
        .go();

    assert!(
        l.rc == 0 && l.said_line(&format!("land {version}")),
        "the installed program was not run: {}",
        l.all()
    );
    assert_eq!(
        read(&fake.join("cargo")),
        format!(
            "install --quiet --locked --git https://github.com/grenudi/ideal-agent --tag v{version} --root {}/land/{version} land\n",
            data.display()
        )
    );
}
