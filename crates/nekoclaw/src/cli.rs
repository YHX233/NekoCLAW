use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "nekoclaw")]
#[command(author = "NekoCLAW Team")]
#[command(version)]
#[command(about = "A local-first AI Agent platform", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
    
    #[arg(short, long, global = true)]
    pub verbose: bool,
    
    #[arg(short, long, global = true)]
    pub config: Option<String>,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    Start {
        #[arg(short, long, default_value = "18765")]
        port: u16,
        
        #[arg(short, long, default_value = "127.0.0.1")]
        host: String,
        
        #[arg(long)]
        no_tui: bool,
    },
    
    Auth {
        #[command(subcommand)]
        command: AuthCommands,
    },
    
    Config {
        #[command(subcommand)]
        command: ConfigCommands,
    },
    
    Session {
        #[command(subcommand)]
        command: SessionCommands,
    },
    
    Doctor,
    
    Version,
}

#[derive(Debug, Subcommand)]
pub enum AuthCommands {
    Code {
        #[arg(short, long)]
        long_term: bool,
        
        #[arg(short = 'H', long)]
        hours: Option<i64>,
        
        #[arg(short, long)]
        description: Option<String>,
    },
    
    List,
    
    Revoke {
        device_id: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum ConfigCommands {
    Show,
    
    Edit,
    
    Init,
}

#[derive(Debug, Subcommand)]
pub enum SessionCommands {
    List,
    
    New {
        name: Option<String>,
        
        #[arg(short, long)]
        model: Option<String>,
    },
    
    Delete {
        name: String,
    },
    
    Clear {
        #[arg(short, long, default_value = "main")]
        session: String,
    },
}

pub fn parse() -> Cli {
    Cli::parse()
}
