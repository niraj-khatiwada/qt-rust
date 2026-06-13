import QtQuick
import QtQuick.Controls
import com.qt_rust.demo

ApplicationWindow {
    id: root
    visible: true
    width: 300
    height: 200
    title: "Rust + Qt6"

    Column {
        anchors.centerIn: parent
        spacing: 20

        CounterCXX {
            id: myCounter
            count: 1
        }

        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            font.pixelSize: 40
            // This automatically updates whenever myCounter.count changes
            text: qsTr("Number: %1").arg(myCounter.count)
        }

        Button {
            anchors.horizontalCenter: parent.horizontalCenter
            text: qsTr("Increment")

            // Call the Rust #[qinvokable] function here
            onClicked: {
                myCounter.increment()
            }
        }
    }
}
