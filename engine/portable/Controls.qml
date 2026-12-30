// SPDX-License-Identifier: MIT
// Open with Qt's qml runner from the extracted SDK. All assets are local.
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import "icons.mjs" as Symbols

ApplicationWindow {
    id: app
    property bool calm: false
    width: 720
    height: 646
    minimumWidth: 340
    minimumHeight: 360
    visible: true
    title: "Forma · Symbols"
    color: theme.background
    FontLoader { id: bodyFont; source: "../assets/Outfit-Regular.ttf" }
    FontLoader { id: headingFont; source: "../assets/SpaceGrotesk-VF.ttf" }
    FormaTokens { id: theme }
    readonly property var icons: Symbols.inventory.families.reduce((all, group) => all.concat(group.icons), [])
    readonly property var selected: icons[Math.max(0, grid.currentIndex)]
    readonly property real margin: theme.padding * 1.5

    Text {
        id: heading
        x: app.margin
        y: app.margin
        font.family: headingFont.name
        font.pixelSize: theme.title
        font.weight: Font.DemiBold
        color: theme.backgroundInk
        text: "Symbols"
    }
    AbstractButton {
        id: toggle
        anchors.right: parent.right
        anchors.rightMargin: app.margin
        anchors.verticalCenter: heading.verticalCenter
        width: theme.row; height: width
        text: theme.light ? "Dark theme" : "Light theme"
        onClicked: theme.light = !theme.light
        background: Rectangle {
            radius: height / 2
            color: theme.well
            border.color: toggle.visualFocus ? theme.focus : "transparent"
            border.width: theme.focusWidth
        }
        FormaIcon {
            anchors.centerIn: parent
            action: theme.light ? "moon" : "sun"
            ink: theme.wellInk
        }
    }

    Rectangle {
        id: preview
        x: app.margin
        y: heading.y + heading.height + theme.padding
        width: parent.width - x * 2
        height: 96
        color: theme.well
        radius: theme.radius * 2
        FormaIcon {
            id: hero
            calm: app.calm
            anchors.verticalCenter: parent.verticalCenter
            x: theme.padding
            action: app.selected.id
            width: 44; height: 44
            ink: theme.readable(theme.accent, theme.well, 3)
        }
        Column {
            anchors.verticalCenter: parent.verticalCenter
            x: hero.x + hero.width + theme.padding
            width: parent.width - x - theme.padding
            spacing: 4
            Text {
                width: parent.width
                text: app.selected.id
                font.family: headingFont.name
                font.pixelSize: theme.title
                color: theme.wellInk
                elide: Text.ElideRight
            }
            Text {
                width: parent.width
                text: "Glyph::" + app.selected.name
                font.family: bodyFont.name
                font.pixelSize: theme.label
                color: theme.readable(theme.muted, theme.well, 4.5)
                elide: Text.ElideRight
            }
        }
    }

    GridView {
        id: grid
        anchors { top: preview.bottom; left: parent.left; right: parent.right; bottom: parent.bottom; margins: app.margin }
        cellWidth: width / Math.max(1, Math.floor(width / 52))
        cellHeight: 52
        clip: true
        focus: true
        model: app.icons
        keyNavigationEnabled: true
        Keys.onSpacePressed: hero.replay()
        Keys.onReturnPressed: hero.replay()
        onCurrentIndexChanged: if (currentItem) hero.replay()
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar { }
        delegate: AbstractButton {
            id: tile
            required property int index
            required property var modelData
            width: grid.cellWidth
            height: grid.cellHeight
            text: modelData.id
            readonly property bool chosen: GridView.isCurrentItem
            focusPolicy: Qt.NoFocus
            onClicked: {
                grid.forceActiveFocus()
                if (chosen) hero.replay()
                else grid.currentIndex = index
            }
            background: Rectangle {
                anchors.fill: parent; anchors.margins: 3
                radius: theme.radius
                color: tile.chosen ? theme.accent : tile.hovered ? theme.well : "transparent"
            }
            FormaIcon {
                action: tile.modelData.id
                anchors.centerIn: parent
                width: 22; height: 22
                ink: tile.chosen ? theme.primaryInk : tile.hovered ? theme.wellInk : theme.backgroundInk
            }
        }
    }
}
