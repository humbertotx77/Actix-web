use actix_web::{get, App, HttpServer, Responder, HttpResponse};
use actix_cors::Cors; // Habilitar CORS
use sysinfo::{System}; // Solo importar System y SystemExt
use serde::Serialize; // Necesario para serializar datos a JSON
use std::sync::{Arc, Mutex};

// Definir una estructura para la respuesta
#[derive(Serialize)]
struct MetricsResponse {
    cpu_usage: f32,
    memory: String,
    swap: String,
}

struct AppState {
    system: Mutex<System>,
}

#[get("/metrics")]
async fn metrics(data: actix_web::web::Data<Arc<AppState>>) -> impl Responder {
    let mut system = data.system.lock().unwrap();
    system.refresh_all(); // Refrescar información del sistema

    // Obtener el uso global de la CPU
    let cpu_usage = system.global_cpu_usage();  // Método correcto

    // Obtener información de memoria
    let memory_used = system.used_memory();
    let total_memory = system.total_memory();
    let swap_used = system.used_swap();
    let total_swap = system.total_swap();

    // Crear una instancia de MetricsResponse con los valores formateados
    let response = MetricsResponse {
        cpu_usage,
        memory: format!("{}/{}", memory_used / 1024, total_memory / 1024),
        swap: format!("{}/{}", swap_used / 1024, total_swap / 1024),
    };

    // Convertir la respuesta a JSON
    let json_response = serde_json::to_string(&response).unwrap();

    HttpResponse::Ok()
        .content_type("application/json")
        .body(json_response)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let system = System::new(); // Crear sistema con la configuración predeterminada
    let data = Arc::new(AppState { system: Mutex::new(system) });

    HttpServer::new(move || {
        App::new()
            .app_data(actix_web::web::Data::new(data.clone()))
            .wrap(Cors::default().allow_any_origin()) // Habilitar CORS
            .service(metrics)
    })
    .bind("127.0.0.1:8090")?
    .run()
    .await
}
