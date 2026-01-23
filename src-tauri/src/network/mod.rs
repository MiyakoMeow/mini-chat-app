pub mod discovery;
pub mod websocket;
pub mod http;

pub use discovery::DiscoveryService;
pub use websocket::WebSocketService;
pub use http::HttpService;