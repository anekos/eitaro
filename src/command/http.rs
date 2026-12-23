
use std::path::PathBuf;

use actix_cors::Cors;
use actix_web::{App, HttpServer, Responder, web, http::header};
use serde::Deserialize;
use clap::Parser;

use crate::dictionary::Dictionary;
use crate::errors::AppError;
use crate::screen::{Screen, Opt as ScreenOpt};



#[derive(Parser, Debug)]
#[command(name = "server")]
pub struct Opt {
    /// "host:port" to listen
    pub bind_to: Option<String>,
    /// Ignore not found
    #[arg(short = 'i', long = "ignore")]
    pub ignore_not_found: bool,
    /// Output to
    #[command(subcommand)]
    pub screen: ScreenOpt,
}

#[derive(Clone)]
struct State {
    pub dictionary_path: PathBuf,
    pub ignore_not_found: bool,
    pub screen: Screen,
}

#[derive(Deserialize)]
pub struct GetWord {
    word: String,
}

pub fn start_server(opt: Opt, dictionary_path: PathBuf) -> Result<(), AppError> {
    let bind_to = opt.bind_to.unwrap_or_else(|| "127.0.0.1:8116".to_owned());
    let state = State {
        dictionary_path: dictionary_path.clone(),
        ignore_not_found: opt.ignore_not_found,
        screen: Screen::new(opt.screen, dictionary_path, bind_to.clone())
    };
    let server = HttpServer::new(move || {
        let state= state.clone();
        App::new()
            .wrap(
                Cors::default()
                    .allowed_origin("http://localhost:8080")
                    .allowed_methods(vec!["GET", "POST"])
                    .allowed_headers(vec![header::AUTHORIZATION, header::ACCEPT])
                    .allowed_header(header::CONTENT_TYPE)
                    .max_age(3600)
                    // Reject requests from other origins (as actix-cors 0.1 did)
                    .block_on_origin_mismatch(true),
            )
            .route("/ack", web::get().to(on_ack))
            .route("/word/{word}", web::get().to(on_get_word))
            .app_data(web::Data::new(state))
    });

    actix_web::rt::System::new().block_on(server.bind(bind_to)?.run())?;

    Ok(())
}

async fn on_ack() -> impl Responder {
    "␆"
}

async fn on_get_word(state: web::Data<State>, param: web::Path<GetWord>) -> impl Responder {
    let param = param.into_inner();
    // Dictionary lookup and Screen#print_opt block, so run them on the blocking thread pool
    web::block(move || get_word(&state, &param)).await.unwrap_or(None)
}

fn get_word(state: &State, param: &GetWord) -> Option<String> {
    match Dictionary::get_word(&state.dictionary_path, &param.word) {
        Ok(entries) => {
            if !state.ignore_not_found || entries.is_some() {
                state.screen.print_opt(entries.clone());
            }
            if let Some(entries) = entries {
                let mut content = vec![];
                for entry in &entries {
                    content.push(format!("#{}", entry.key));
                    // content.push(entry.content);
                }

                Some(content.join("\n"))
            } else {
                None
            }
        },
        Err(err) => panic!("Not implemented: {}", err)
    }
}
