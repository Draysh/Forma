// SPDX-License-Identifier: MIT
// A paint-only child. The host button owns input, focus and accessible text.
import QtQuick
import QtQuick.Shapes
import "icons.mjs" as Symbols

Item {
    id: root
    required property string action
    property color ink: "white"
    property bool rightToLeft: Qt.application.layoutDirection === Qt.RightToLeft
    property bool calm: false
    readonly property var entry: Symbols.resolveIcon(action, rightToLeft)
    readonly property var mark: entry.mark
    readonly property var vector: mark.vector || null
    readonly property real unit: Math.min(width, height) / mark.viewBox[2]
    implicitWidth: 18
    implicitHeight: implicitWidth
    baselineOffset: (height - mark.viewBox[3] * unit) / 2 + mark.baseline * unit

    function replay() {
        if (visible && !calm) gesture.restart()
    }
    onEntryChanged: gesture.stop()
    onVisibleChanged: if (!visible) gesture.stop()
    onCalmChanged: if (calm) gesture.stop()
    NumberAnimation {
        id: gesture
        target: face
        property: "phase"
        from: 0
        to: root.mark.frames.length + 1
        duration: (root.mark.frames.length + 1) * root.entry.stepMs
        onStopped: face.phase = 0
    }

    Item {
        id: face
        width: root.mark.viewBox[2]
        height: root.mark.viewBox[3]
        anchors.centerIn: parent
        anchors.alignWhenCentered: false
        scale: root.unit
        property real phase: 0
        readonly property int step: Math.floor(phase)
        readonly property var pose: {
            const identity = [1, 0, 0, 1, 0, 0]
            if (!root.vector || !phase) return identity
            const a = root.vector.poses[step - 1] || identity
            const b = root.vector.poses[step] || identity
            return a.map((v, i) => v + (b[i] - v) * (phase - step))
        }

        function pixels() {
            const frame = root.mark.frames[step - 1]
            const rows = frame || root.mark.rows
            const inset = frame ? root.mark.inset : 0
            let path = ""
            for (let y = 0; y < rows.length; ++y) {
                for (let x = 0; x < rows.length; ++x) {
                    if (rows[y] & (1 << (rows.length - 1 - x)))
                        path += "M" + (x - inset) + " " + (y - inset) + "h1v1h-1Z"
                }
            }
            return path
        }

        Shape {
            anchors.fill: parent
            preferredRendererType: Shape.CurveRenderer
            transform: Matrix4x4 {
                matrix: Qt.matrix4x4(face.pose[0], face.pose[2], 0, face.pose[4],
                                     face.pose[1], face.pose[3], 0, face.pose[5],
                                     0, 0, 1, 0, 0, 0, 0, 1)
            }
            ShapePath {
                strokeWidth: -1
                fillColor: root.ink
                PathSvg { path: root.vector ? root.vector.fill : face.pixels() }
            }
            ShapePath {
                strokeWidth: root.vector ? root.vector.width : -1
                strokeColor: root.ink
                fillColor: "transparent"
                capStyle: ShapePath.RoundCap
                joinStyle: ShapePath.RoundJoin
                PathSvg { path: root.vector ? root.vector.stroke : "" }
            }
        }
    }
}
