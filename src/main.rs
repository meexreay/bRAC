use std::{error::Error, sync::Arc};

use arti_client::{BootstrapBehavior, TorClient, TorClientConfig, config::CfgPath};
use bRAC::chat::{
    config::{Args, Config, get_config_path, load_config}, ctx::Context,
};
use bRAC::proto::{connect, read_messages, send_message};
use clap::Parser;
use tokio::runtime::Runtime;
use tor_rtcompat::PreferredRuntime;

async fn create_tor_client() -> Result<Arc<TorClient<PreferredRuntime>>, Box<dyn Error>> {
    let mut config = TorClientConfig::builder();
    config.storage().cache_dir(CfgPath::new("/tmp/arti-cache".to_string()));
    config.storage().state_dir(CfgPath::new("/tmp/arti".to_string()));
    let tor_client = TorClient::builder()
        .config(config.build()?)
        .bootstrap_behavior(BootstrapBehavior::Manual)
        .create_unbootstrapped()?;

    tokio::spawn({
        let tor_client = tor_client.clone();
        async move { 
            while let Err(e) = tor_client.bootstrap().await {
                eprintln!("unable to bootstrap -> {e:?}");
            }
        }
    });

    Ok(tor_client)
}

async fn startup_stuff(config: Config, args: Args) -> Option<Arc<Context>> {
    let tor_client = create_tor_client().await.expect("unable to create tor client");

    if args.read_messages {
        let mut stream =
            connect(&config.host, tor_client.clone()).await.expect("Error reading message");

        print!(
            "{}",
            read_messages(&mut stream, config.max_messages, 0, false).await
                .ok()
                .flatten()
                .expect("Error reading messages")
                .0
                .join("\n")
        );
    }

    if let Some(message) = &args.send_message {
        let mut stream =
            connect(&config.host, tor_client.clone()).await.expect("Error sending message");

        send_message(&mut stream, message).await.expect("Error sending message");
    }

    if args.send_message.is_some() || args.read_messages {
        return None;
    }

    Some(Arc::new(Context::new(&config, tor_client)))
}

fn main() {
    let args = Args::parse();

    let config_path = get_config_path();

    if args.config_path {
        print!("{}", config_path.to_string_lossy());
        return;
    }

    let mut config = load_config(config_path);

    args.patch_config(&mut config);

    let rt = Runtime::new().unwrap();

    let context = rt.block_on(startup_stuff(config, args));

    if let Some(context) = context {
        #[cfg(feature = "gtk")]
        {
            use bRAC::chat::run_main_loop;
            run_main_loop(context.clone(), rt);
        }
    }
}
