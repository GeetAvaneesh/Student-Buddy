use yew::Renderer;
use tracker_personal::app::App;

fn main() {
    // Initialize logger (so you can see log::info! etc. in the browser console)
    wasm_logger::init(wasm_logger::Config::default());
    
    // Start rendering the Yew app
    Renderer::<App>::new().render();
}

