// src/main.rs
use cxx_qt::casting::Upcast;
use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QQmlEngine, QUrl};
use std::pin::Pin;

mod cxx_bridge;

fn main() {
    let mut app = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();

    // Fix the resource path here:
    if let Some(engine) = engine.as_mut() {
        // Change "src/ui/main.qml" to "qml/main.qml"
        engine.load(&QUrl::from("qrc:/qt/qml/com/qt_rust/demo/src/ui/main.qml"));
    }

    if let Some(engine) = engine.as_mut() {
        let engine: Pin<&mut QQmlEngine> = engine.upcast_pin();
        engine
            .on_quit(|_| {
                println!("QML Quit!");
            })
            .release();
    }

    if let Some(app) = app.as_mut() {
        app.exec();
    }
}
