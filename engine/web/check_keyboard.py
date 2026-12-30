"""Optional Qt WebEngine smoke test. Run after build-web.sh with PySide6 installed."""
import os
from pathlib import Path
import tempfile

from PySide6.QtCore import QEventLoop, Qt, QTimer, QUrl
from PySide6.QtGui import QInputMethodEvent
from PySide6.QtTest import QTest
from PySide6.QtWebEngineWidgets import QWebEngineView
from PySide6.QtWidgets import QApplication


def exercise(view, width):
    def js(code):
        loop = QEventLoop()
        results = []
        timer = QTimer()
        timer.setSingleShot(True)
        timer.timeout.connect(loop.quit)
        timer.start(3000)
        view.page().runJavaScript(code, 0, lambda value: (results.append(value), loop.quit()))
        loop.exec()
        assert results, f"Browser timed out evaluating {code}"
        return results[0]

    def key(code, modifiers=Qt.NoModifier):
        QTest.keyClick(view.focusProxy(), code, modifiers)
        QTest.qWait(120)

    def wait_for(expression):
        for _ in range(60):
            if js(expression):
                return
            QTest.qWait(50)
        raise AssertionError(expression)

    view.resize(width, 720)
    wait_for('!!document.querySelector("#control-60")')
    js("document.querySelector('#control-60').focus()")
    key(Qt.Key_Home)
    key(Qt.Key_PageUp)
    key(Qt.Key_Right)
    wait_for("document.activeElement.value === '11'")
    assert js("document.activeElement.getAttribute('aria-valuetext')") == "11 of 100"
    key(Qt.Key_K, Qt.ControlModifier)
    wait_for("document.activeElement.id === 'control-340'")
    highlighted = "document.getElementById(document.activeElement.getAttribute('aria-activedescendant'))"
    key(Qt.Key_Down)
    wait_for(f"{highlighted}?.getAttribute('aria-posinset') === '2'")
    key(Qt.Key_PageDown)
    wait_for(f"{highlighted}?.getAttribute('aria-posinset') === '7'")
    assert js(f"{highlighted}.getAttribute('aria-selected')") == "true"
    assert js(f"{highlighted}.parentNode.id") == "command-results"
    # A marked string belongs to the input method until commit.
    QApplication.sendEvent(view.focusProxy(), QInputMethodEvent("に", []))
    wait_for("document.activeElement.composing === true")
    assert js(f"{highlighted}?.getAttribute('aria-posinset')") == "7"
    event = QInputMethodEvent()
    event.setCommitString("日本語")
    QApplication.sendEvent(view.focusProxy(), event)
    wait_for("document.activeElement.value === '日本語' && !document.activeElement.composing")
    wait_for("!document.activeElement.hasAttribute('aria-activedescendant')")
    assert js("document.activeElement.id") == "control-340"
    key(Qt.Key_Escape)
    wait_for("document.activeElement.id === 'control-60'")
    print(f"{width}px range, command results, composition and focus restoration passed")


if __name__ == "__main__":
    page = Path(__file__).resolve().parents[1] / "Moonrise Volume.html"
    if not page.is_file():
        raise SystemExit("Run build-web.sh first")
    with tempfile.TemporaryDirectory() as profile:
        os.environ["HOME"] = profile
        os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
        app = QApplication(["forma-check"])
        browser = QWebEngineView()
        browser.show()
        browser.activateWindow()
        browser.setFocus()
        browser.load(QUrl.fromLocalFile(str(page)))
        for size in (960, 390):
            exercise(browser, size)
        browser.close()
