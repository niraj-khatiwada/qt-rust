use core::pin::Pin;

#[cxx_qt::bridge]
pub mod cxx_bridge {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(i32, count)]
        #[namespace = "counterCXX"]
        type CounterCXX = super::Counter;

        #[qinvokable]
        #[cxx_name = "increment"]
        fn increment(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct Counter {
    pub count: i32,
}

impl cxx_bridge::CounterCXX {
    pub fn increment(self: Pin<&mut Self>) {
        let current_count = *self.count();
        self.set_count(current_count + 1);
    }
}
