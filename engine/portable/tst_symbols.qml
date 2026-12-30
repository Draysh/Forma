// SPDX-License-Identifier: MIT
// Optional Qt Test coverage for the exported, offline SDK.
import QtQuick
import QtTest
import "icons.mjs" as Symbols

Rectangle {
    width: 384; height: 256
    color: "black"
    FormaTokens { id: theme }
    FormaIcon { id: probe; visible: false; action: "missing-action" }
    Grid {
        id: sheet
        anchors.fill: parent
        columns: 12
        Repeater {
            id: marks
            model: Symbols.inventory.families.reduce((all, group) => all.concat(group.icons), [])
            FormaIcon {
                required property var modelData
                width: 32; height: 32
                action: modelData.id
                ink: "white"
            }
        }
    }
    TestCase {
        name: "PortableSymbols"
        when: windowShown
        function test_inventory() {
            compare(Symbols.inventory.schema, 1)
            compare(marks.count, 96)
            // The offscreen scene can already be idle by windowShown.
            // Finish grid layout, then grab the current frame synchronously.
            verify(waitForPolish(sheet))
            const picture = grabImage(sheet)
            const cell = picture.width / 12
            for (let i = 0; i < marks.count; i++) {
                const child = marks.itemAt(i)
                compare(child.mark.id, child.action)
                verify(child.baselineOffset > 0 && child.baselineOffset <= 32)
                const x = Math.round(i % 12 * cell), y = Math.round(Math.floor(i / 12) * cell)
                let drawn = false
                for (let row = 2; row < cell - 2 && !drawn; row++) {
                    for (let col = 2; col < cell - 2; col++) {
                        if (picture.red(x + col, y + row) > 100) { drawn = true; break }
                    }
                }
                verify(drawn, child.action)
            }
        }
        function test_aliases() {
            compare(probe.mark.id, "question")
            probe.action = "back"
            probe.rightToLeft = true
            compare(probe.mark.id, "right")
            probe.rightToLeft = false
            compare(probe.mark.id, "left")
            probe.action = "previous-cut"
            probe.rightToLeft = true
            compare(probe.mark.id, "previous-cut")
        }
        function test_pairs() {
            for (const light of [false, true]) {
                theme.light = light
                for (const role in theme.catalog.pairs) {
                    const [base, kind] = theme.catalog.pairs[role]
                    verify(theme.contrast(theme[role], theme[base]) >= theme.catalog.contrast[kind], role)
                }
                for (const pair of theme.catalog.accents) {
                    theme.accent = pair[light ? "light" : "dark"]
                    verify(theme.contrast(theme.primaryInk, theme.accent) >= 4.5, pair.name)
                }
            }
        }
    }
}
