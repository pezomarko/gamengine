//! gm-tools: the asset pipeline CLI (PLAN.md 11.5) and the CI budget gates (2.6, 2.7).
#![forbid(unsafe_code)]

mod arena;
mod budget;
mod clips;
mod content;
mod crouch;
mod dungeon;
mod fixtures;
mod gen3d;
mod glb;
mod grips;
mod hubcli;
mod kinds;
mod land;
mod mapbuild;
mod mapcheck;
mod mapgen;
mod model;
mod music;
mod northgate;
mod piece;
mod posed;
mod propsmap;
mod replay;
mod samples;
mod scene_pack;
mod scenery;
mod scenes;
mod tiles;
mod title;
mod town;
mod vocab;
mod wad;
mod web;
mod words;

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "gm-tools",
    version,
    about = "gamengine asset, map and budget tooling"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Texture WADs and palettes.
    Wad {
        #[command(subcommand)]
        cmd: WadCmd,
    },
    /// Land (docs/WORLD.md 15): build a land's directory from its inputs, check it, draw it.
    Land {
        #[command(subcommand)]
        cmd: land::LandCmd,
    },
    /// Map compilation (ericw-tools wrapper) and inspection.
    Map {
        #[command(subcommand)]
        cmd: MapCmd,
    },
    /// Asset budgets (budgets.toml).
    Budget {
        #[command(subcommand)]
        cmd: BudgetCmd,
    },
    /// Avatar models (docs/MODELS.md): check, template, generate, upload, wear.
    Model {
        #[command(subcommand)]
        cmd: ModelCmd,
    },
    /// Moderation (docs/MODELS.md 10): the queue, decisions, takedowns, privileges.
    Mod {
        #[command(subcommand)]
        cmd: hubcli::ModCmd,
    },
    /// Hub accounts and test setup.
    Hub {
        #[command(subcommand)]
        cmd: hubcli::HubCmd,
    },
    /// Replays (docs/ANTICHEAT.md 3): what a .gmr holds and its aim statistics.
    Replay {
        #[command(subcommand)]
        cmd: replay::ReplayCmd,
    },
    /// Scenes (docs/SCENES.md 8.2): the scene table against the tables its beats name,
    /// and against the built maps: every mark of every anchor, every shot's eye.
    Scenes {
        #[command(subcommand)]
        cmd: scenes::ScenesCmd,
    },
    /// Words (docs/WORDS.md 6): check the words table against its lint and the content,
    /// write the browser's blob.
    Words {
        #[command(subcommand)]
        cmd: words::WordsCmd,
    },
    /// Content (docs/CONTENT.md 5): check the tables and their looks, build the bundle, report.
    Content {
        #[command(subcommand)]
        cmd: content::ContentCmd,
    },
    /// Music (docs/MUSIC.md 13): the streams built from their scores and checked, the bank
    /// against its pin, a piece rendered to a WAV by the game's own code.
    Music {
        #[command(subcommand)]
        cmd: music::MusicCmd,
    },
    /// Recorded sounds (docs/SOUND.md 2.3): the bank of the abilities' sounds built from its
    /// table and the recordings, and checked against the two.
    Samples {
        #[command(subcommand)]
        cmd: samples::SamplesCmd,
    },
    /// World art (docs/CONTENT.md 14): the scenery models, their table, pictures of them.
    Art {
        #[command(subcommand)]
        cmd: scenery::ArtCmd,
    },
    /// The fixtures' models (docs/CONTENT.md 14.8): doors, chests and keys, a body and its
    /// moving parts each a model, their table, pictures of them open.
    Fixtures {
        #[command(subcommand)]
        cmd: fixtures::FixturesCmd,
    },
    /// The library of generated models (docs/CONTENT.md 7.9): its .glb files as the game
    /// reads them.
    Gen3d {
        #[command(subcommand)]
        cmd: gen3d::Gen3dCmd,
    },
    /// The browser page's share of the game's data (docs/WEB.md 5): its strings as
    /// `page.en.json` and its two faces, cut to the characters the game's own faces draw,
    /// as `fonts/*.ttf`.
    Web {
        #[arg(long, default_value = "assets/words/en.toml")]
        words: PathBuf,
        /// The interface's directory: `skin.toml` and the faces it names.
        #[arg(long, default_value = "assets/content/ui")]
        ui: PathBuf,
        /// The directory to write under, `target/web/assets` by custom.
        #[arg(long)]
        out: PathBuf,
    },
    /// The scene table as a zone sends it, for the scenes' bench (docs/SCENES.md 8.1):
    /// what `gm-client --scene KEY --scene-pack FILE` plays offline.
    ScenePack {
        #[arg(long, default_value = "assets/content")]
        content: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
}

#[derive(Subcommand)]
enum ModelCmd {
    /// Run the hub's ingestion on a local .glb: every violation, or the .gmm and its preview.
    Ingest {
        file: PathBuf,
        /// The archetype frame the model is for: colossus, striker, caster, infiltrator.
        #[arg(long)]
        frame: String,
        /// Where to write <name>.gmm and <name>.preview.png (default: next to the file).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Write the frame's mannequin on the standard rig as a .glb to start from.
    Template {
        #[arg(long)]
        frame: String,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Generate distinct avatars at the budget ceiling (tests, benchmarks, the acceptance run).
    Synth {
        #[arg(long, default_value_t = 100)]
        count: u32,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Side of the painted atlas.
        #[arg(long, default_value_t = 1024)]
        side: u32,
        /// Frames to cycle through (default: all four).
        #[arg(long, value_delimiter = ',')]
        frames: Vec<String>,
        /// Also write each avatar's ingested .gmm.
        #[arg(long)]
        ingest: bool,
    },
    #[command(flatten)]
    Hub(hubcli::HubModelCmd),
}

#[derive(Subcommand)]
enum WadCmd {
    /// Generate the palette, and the WAD of stand-ins from the tiles' pictures
    /// (deterministic output; CONTENT.md 15).
    Make {
        #[arg(long, default_value = "assets/textures/base.wad")]
        out: PathBuf,
        #[arg(long, default_value = "assets/textures/palette.lmp")]
        palette: PathBuf,
        /// The directory of textures.toml and the pictures.
        #[arg(long, default_value = "assets/textures")]
        tiles: PathBuf,
    },
    /// List the textures in a WAD.
    List { wad: PathBuf },
}

#[derive(Subcommand)]
enum MapCmd {
    /// Compile a .map with qbsp, vis and light into <out>/<name>.bsp plus <name>.lit.
    Build {
        map: PathBuf,
        #[arg(long, default_value = "assets/maps/built")]
        out: PathBuf,
        #[arg(long, default_value = "assets/textures")]
        wad_dir: PathBuf,
        /// Directory holding qbsp, vis and light. Default: $ERICW_TOOLS_DIR, then
        /// tools/ericw-tools, then PATH.
        #[arg(long)]
        tools_dir: Option<PathBuf>,
        /// Emit BSP2 (32-bit indices) instead of BSP29.
        #[arg(long)]
        bsp2: bool,
        /// Fast vis, for iteration only.
        #[arg(long)]
        fast: bool,
        /// Skip the light stage.
        #[arg(long)]
        no_light: bool,
    },
    /// Write the generated 8v8 arena source map.
    GenArena {
        #[arg(long, default_value = "assets/maps/src/arena.map")]
        out: PathBuf,
        /// Write nothing: fail unless the file is what the generator writes.
        #[arg(long)]
        check: bool,
    },
    /// Write the generated town source map: the market square of Phase 6.
    GenTown {
        #[arg(long, default_value = "assets/maps/src/town.map")]
        out: PathBuf,
        #[arg(long)]
        check: bool,
    },
    /// Write the generated tutorial dungeon source map (Phase 7).
    GenDungeon {
        #[arg(long, default_value = "assets/maps/src/dungeon.map")]
        out: PathBuf,
        #[arg(long)]
        check: bool,
    },
    /// Write the generated title scene: the road at dusk behind the front screens.
    GenTitle {
        #[arg(long, default_value = "assets/maps/src/title.map")]
        out: PathBuf,
        #[arg(long)]
        check: bool,
    },
    /// Write the North Gate, a piece of the land (docs/WORLD.md 15): the gatehouse the land
    /// places at the City's wall and holes itself under.
    GenNorthGate {
        #[arg(long, default_value = "assets/maps/src/north_gate.map")]
        out: PathBuf,
        #[arg(long)]
        check: bool,
    },
    /// Write a piece of the land from its table (docs/WORLD.md 2.2): a building one walks
    /// into, the designer's table brush by brush (`assets/land/valley/church.csv`), into
    /// `assets/maps/src/<name>.map`.
    GenPiece {
        table: PathBuf,
        /// Default: `assets/maps/src/<the piece's name>.map`.
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long)]
        check: bool,
    },
    /// Write the vocabulary's proving ground: one of everything a generator can write,
    /// compiled for the tests (docs/BUILDING.md, "Maps").
    GenVocab {
        #[arg(long, default_value = "assets/maps/src/vocab.map")]
        out: PathBuf,
        #[arg(long)]
        check: bool,
    },
    /// Write the props' showing ground: every model of the scenery table in a sunlit
    /// court (LOOK.md 16). Not a game map: build it to look at the pack or to bench it.
    GenProps {
        #[arg(long, default_value = "target/maps/props.map")]
        out: PathBuf,
    },
    /// Check compiled maps: every entity is of the vocabulary and has its keys, goals and
    /// places are named once, props name models of the scenery list, every place a body is
    /// meant to reach is on the nav grid, the lightmaps fit the client's atlas.
    Check {
        #[arg(required = true)]
        maps: Vec<PathBuf>,
        /// The scenery list (its tables are the model keys); props go unchecked without it.
        #[arg(long, default_value = "assets/scenery/scenery.toml")]
        scenery: PathBuf,
        /// The tiles' directory (textures.toml): a map's textures go unchecked without it.
        #[arg(long, default_value = "assets/textures")]
        tiles: PathBuf,
        /// The content (trials.toml, quests.toml): a prop's `passed:`/`unpassed:` key must be
        /// a trial or question of it; unchecked without it.
        #[arg(long, default_value = "assets/content")]
        content: PathBuf,
    },
    /// Fail, saying what differs, unless two compiled maps (and their .lit) are byte for
    /// byte the same: a committed map against its rebuild.
    Same {
        a: PathBuf,
        b: PathBuf,
        /// Let the baked light differ as far as another machine's `light` would (at most
        /// 1% of the samples, by 12 of 255 at most); everything else must still be the
        /// same bytes.
        #[arg(long)]
        light_drift: bool,
    },
    /// Merge the crouched hull (MODES.md 3.5) into a compiled .bsp: its source compiled
    /// for Hexen II, whose hull 3 is the crouching player (`map build` does this itself).
    Crouch {
        map: PathBuf,
        bsp: PathBuf,
        #[arg(long, default_value = "assets/textures")]
        wad_dir: PathBuf,
        #[arg(long)]
        tools_dir: Option<PathBuf>,
    },
    /// Print statistics about a compiled .bsp.
    Info { bsp: PathBuf },
}

#[derive(Subcommand)]
enum BudgetCmd {
    /// Check every asset under the given paths; exit 1 on any violation.
    Check {
        #[arg(default_value = "assets")]
        paths: Vec<PathBuf>,
        #[arg(long, default_value = "budgets.toml")]
        budgets: PathBuf,
    },
    /// Prove the checker rejects an over-budget model and accepts an in-budget one.
    SelfTest {
        #[arg(long, default_value = "budgets.toml")]
        budgets: PathBuf,
    },
}

/// Write a generated map source to `out`, or with `check` fail unless `out` already is it.
fn generated(name: &str, text: &str, out: &std::path::Path, check: bool) -> Result<()> {
    if check {
        let committed = std::fs::read_to_string(out)
            .map_err(|e| anyhow::anyhow!("reading {}: {e}", out.display()))?;
        if committed != text {
            anyhow::bail!(
                "{} is not what `gm-tools map gen-{name}` writes: regenerate it, rebuild the \
                 map and commit both",
                out.display()
            );
        }
        println!("gen-{name}: {} is the generator's output", out.display());
        return Ok(());
    }
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(out, text)?;
    println!("gen-{name}: {} bytes -> {}", text.len(), out.display());
    Ok(())
}

fn map(cmd: MapCmd) -> Result<()> {
    match cmd {
        MapCmd::Build {
            map,
            out,
            wad_dir,
            tools_dir,
            bsp2,
            fast,
            no_light,
        } => {
            let tools = mapbuild::find_tools(tools_dir.as_deref())?;
            let opts = mapbuild::BuildOptions {
                out_dir: out,
                wad_dir,
                bsp2,
                fast,
                no_light,
            };
            let bsp = mapbuild::build(&map, &opts, &tools)?;
            mapbuild::info(&bsp)
        }
        MapCmd::Crouch {
            map,
            bsp,
            wad_dir,
            tools_dir,
        } => {
            let tools = mapbuild::find_tools(tools_dir.as_deref())?;
            crouch::add(&map, &bsp, &wad_dir, &tools)?;
            mapbuild::info(&bsp)
        }
        MapCmd::Info { bsp } => mapbuild::info(&bsp),
        MapCmd::GenArena { out, check } => generated("arena", &arena::generate(), &out, check),
        MapCmd::GenTown { out, check } => generated("town", &town::generate(), &out, check),
        MapCmd::GenDungeon { out, check } => {
            generated("dungeon", &dungeon::generate(), &out, check)
        }
        MapCmd::GenTitle { out, check } => generated("title", &title::generate(), &out, check),
        MapCmd::GenVocab { out, check } => generated("vocab", &vocab::generate(), &out, check),
        MapCmd::GenNorthGate { out, check } => {
            generated("north-gate", &northgate::generate(), &out, check)
        }
        MapCmd::GenPiece { table, out, check } => {
            let (name, text) = piece::generate_from(&table)?;
            let out = out.unwrap_or_else(|| PathBuf::from(format!("assets/maps/src/{name}.map")));
            generated("piece", &text, &out, check)
        }
        MapCmd::GenProps { out } => generated("props", &propsmap::generate(), &out, false),
        MapCmd::Check {
            maps,
            scenery,
            tiles,
            content,
        } => mapcheck::check_cli(&maps, &scenery, &tiles, &content),
        MapCmd::Same { a, b, light_drift } => mapcheck::same_cli(&a, &b, light_drift),
    }
}

fn main() -> Result<()> {
    // A reader that closes the pipe (`gm-tools replay aim F --shots all | head`) has read
    // what it wanted: that is not a panic worth a message.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = info
            .payload()
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| info.payload().downcast_ref::<&str>().copied())
            .unwrap_or("");
        if message.contains("failed printing to stdout") {
            std::process::exit(0);
        }
        default_hook(info);
    }));
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Content { cmd } => content::run(cmd),
        Cmd::Art { cmd } => scenery::run(cmd),
        Cmd::Fixtures { cmd } => fixtures::run(cmd),
        Cmd::Gen3d { cmd } => gen3d::run(cmd),
        Cmd::Music { cmd } => music::run(cmd),
        Cmd::Samples { cmd } => samples::run(cmd),
        Cmd::Words { cmd } => words::run(cmd),
        Cmd::Web { words, ui, out } => web::run(&words, &ui, &out),
        Cmd::Wad {
            cmd:
                WadCmd::Make {
                    out,
                    palette,
                    tiles,
                },
        } => wad::make(&out, &palette, &tiles),
        Cmd::Wad {
            cmd: WadCmd::List { wad },
        } => wad::list(&wad),
        Cmd::Map { cmd } => map(cmd),
        Cmd::Land { cmd } => land::run(cmd),
        Cmd::Budget {
            cmd: BudgetCmd::Check { paths, budgets },
        } => budget::check_cli(&paths, &budgets),
        Cmd::Budget {
            cmd: BudgetCmd::SelfTest { budgets },
        } => budget::self_test(&budgets),
        Cmd::Model {
            cmd: ModelCmd::Ingest { file, frame, out },
        } => model::ingest(&file, &frame, out.as_deref()),
        Cmd::Model {
            cmd: ModelCmd::Template { frame, out },
        } => model::template(&frame, out.as_deref()),
        Cmd::Model {
            cmd:
                ModelCmd::Synth {
                    count,
                    out,
                    seed,
                    side,
                    frames,
                    ingest,
                },
        } => model::synth_avatars(count, &out, seed, side, &frames, ingest),
        Cmd::Model {
            cmd: ModelCmd::Hub(cmd),
        } => hubcli::model(cmd),
        Cmd::Mod { cmd } => hubcli::moderate(cmd),
        Cmd::Hub { cmd } => hubcli::hub(cmd),
        Cmd::Replay { cmd } => replay::run(cmd),
        Cmd::Scenes { cmd } => scenes::run(cmd),
        Cmd::ScenePack { content, out } => scene_pack::run(&content, &out),
    }
}
