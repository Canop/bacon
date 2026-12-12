mod args;
mod completions;

pub use args::*;

use {
    crate::*,
    anyhow::anyhow,
    clap::{
        CommandFactory,
        Parser,
    },
    schemars::schema_for,
    std::{
        fs,
        io::Write,
    },
};

/// The Write type used by all GUI writing functions
pub type W = std::io::BufWriter<std::io::Stdout>;

/// return the writer used by the application
pub fn writer() -> W {
    std::io::BufWriter::new(std::io::stdout())
}

pub fn run() -> anyhow::Result<()> {
    if std::env::var_os("COMPLETE").is_some() {
        clap_complete::CompleteEnv::with_factory(Args::command).complete();
    }

    let mut args: Args = Args::parse();
    args.fix()?;
    info!("args: {args:#?}");
    let headless = args.headless;

    let mut out = std::io::stdout();

    if args.help {
        args.write_help(&mut out)?;
        return Ok(());
    }

    if args.version {
        writeln!(out, "bacon {}", env!("CARGO_PKG_VERSION"))?;
        return Ok(());
    }

    if args.generate_config_schema {
        let schema = schema_for!(Config);
        let json = serde_json::to_string_pretty(&schema)?;
        writeln!(out, "{json}")?;
        return Ok(());
    }

    if args.prefs {
        let prefs_path =
            bacon_prefs_path().ok_or(anyhow!("No preferences location known for this system."))?;
        if !prefs_path.exists() {
            let Some(prefs_parent) = prefs_path.parent() else {
                anyhow::bail!(
                    "Could not determine parent directory of {prefs_path:?} preferences path"
                );
            };
            fs::create_dir_all(prefs_parent)?;
            fs::write(&prefs_path, DEFAULT_PREFS.trim_start())?;
            // written to stderr to allow initialization with commands like
            //  $EDITOR "$(bacon --prefs)"
            eprintln!("Preferences file written.");
        }
        writeln!(out, "{}", prefs_path.to_string_lossy())?;
        return Ok(());
    }

    let context = Context::new(&args)?;
    debug!("mission context: {context:#?}");

    if args.init {
        let package_config_path = context.package_config_path();
        if !package_config_path.exists() {
            fs::write(&package_config_path, DEFAULT_PACKAGE_CONFIG.trim_start())?;
            eprintln!("bacon project configuration file written.");
        } else {
            eprintln!("bacon configuration file already exists.");
        }
        writeln!(out, "{}", package_config_path.to_string_lossy())?;
        return Ok(());
    }

    #[cfg(unix)]
    if let Some(action) = &args.send {
        socket::send_action(&context, action)?;
        return Ok(());
    }

    let settings = Settings::read(&args, &context)?;

    if args.list_jobs {
        write_jobs(&mut out, &settings)?;
        return Ok(());
    }
    if args.completion_list_jobs {
        let mut keys = settings.jobs.keys().cloned().collect::<Vec<_>>();
        keys.sort();
        for job in keys {
            write!(out, "{job}\0")?;
        }
        out.flush()?;
        return Ok(());
    }

    let mut w = writer();
    let mut app_state = AppState::new(&mut w, headless)?;
    let result = tui::app::run(&mut w, &mut app_state, settings, &args, &context);
    app_state.restore_terminal(&mut w)?;
    result
}
