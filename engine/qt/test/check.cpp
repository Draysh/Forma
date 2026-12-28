#include "../forma_item.h"
#include <QtGui/QGuiApplication>
#include <QtQuick/QQuickWindow>
#include <QtTest/QTest>
#include <memory>

struct Panel;
struct Meta {
  unsigned id, role;
  float x, y, w, h, minimum, maximum, value;
  bool focused, enabled;
  unsigned anchor, caret;
  float caretX;
  const char *label;
  size_t labelLen;
  const char *text;
  size_t textLen;
  const float *stops;
  size_t stopsLen;
};
extern "C" bool panel_control(const Panel *, size_t, Meta *);
extern "C" bool panel_edit(Panel *, unsigned, unsigned, int, int, const char *,
                           size_t);
extern "C" Panel *panel_new();
extern "C" void panel_drop(Panel *);
extern "C" bool panel_event(Panel *, unsigned, float, float, float);
extern "C" FormaItem::Frame panel_render(Panel *, unsigned, unsigned, float,
                                         float);
extern "C" unsigned short panel_value(const Panel *);
#define VERIFY(expr)                                                           \
  do {                                                                         \
    if (!(expr)) {                                                             \
      fprintf(stderr, "Failed at %d: %s\n", __LINE__, #expr);                  \
      return 1;                                                                \
    }                                                                          \
  } while (false)
struct Test {
  std::unique_ptr<Panel, decltype(&panel_drop)> state{panel_new(), panel_drop};
  FormaItem item;
  Test(QQmlEngine &engine, QQuickWindow &view, int y)
      : item(
            view.contentItem(),
            [this](int w, int h, float scale, float dt) {
              return panel_render(state.get(), w, h, scale, dt);
            },
            [this](auto kind, float x, float y, float a) {
              return panel_event(state.get(), kind, x, y, a);
            }) {
    item.setBridge(
        engine,
        [this] {
          QList<FormaItem::Control> out;
          Meta m{};
          for (size_t i = 0; panel_control(state.get(), i, &m); ++i) {
            const QAccessible::Role roles[] = {QAccessible::Slider,
                                               QAccessible::CheckBox,
                                               QAccessible::EditableText};
            FormaItem::Control c{m.id,
                                 roles[m.role],
                                 {m.x, m.y, m.w, m.h},
                                 QString::fromUtf8(m.label, m.labelLen),
                                 m.focused,
                                 m.enabled};
            c.minimum = m.minimum;
            c.maximum = m.maximum;
            c.value = m.value;
            if (c.role == QAccessible::EditableText) {
              c.contents = QString::fromUtf8(m.text, m.textLen);
              c.anchor = m.anchor;
              c.caret = m.caret;
              c.caretX = m.caretX;
              if (m.stopsLen)
                c.stops = QList<float>(m.stops, m.stops + m.stopsLen);
            }
            out.append(c);
          }
          return out;
        },
        [this](unsigned id, auto op, int a, int b, const QString &text) {
          auto bytes = text.toUtf8();
          return panel_edit(state.get(), id, op, a, b, bytes.constData(),
                            bytes.size());
        });
    item.setPosition({0., double(y)});
    item.setSize({360, 128});
  }
  int value() { return panel_value(state.get()); }
};
int main(int argc, char **argv) {
  QGuiApplication app(argc, argv);
  QAccessible::setActive(true);
  QQmlEngine engine;
  QQuickWindow view;
  view.resize(440, 256);
  Test a(engine, view, 0), b(engine, view, 128);
  view.show();
  VERIFY(QTest::qWaitForWindowExposed(&view));
  auto before = view.grabWindow();
  VERIFY(!before.isNull());
  QTest::mouseClick(&view, Qt::LeftButton, Qt::NoModifier, {310, 90});
  VERIFY(a.value() == 0 && b.value() == 100);
  VERIFY(a.item.animating());
  QTest::qWait(750);
  VERIFY(!a.item.animating() && view.grabWindow() != before);
  b.item.forceActiveFocus(Qt::TabFocusReason);
  a.item.forceActiveFocus(Qt::TabFocusReason);
  QTest::keyClick(&view, Qt::Key_Tab);
  QTest::keyClick(&view, Qt::Key_Space);
  VERIFY(a.value() == 100);
  QTest::keyClick(&view, Qt::Key_Tab);
  VERIFY(b.item.hasActiveFocus());
  QTest::keyClick(&view, Qt::Key_Left);
  VERIFY(b.value() == 99 && a.value() == 100);
  QTest::keyClick(&view, Qt::Key_Backtab);
  VERIFY(a.item.hasActiveFocus());
  b.item.setWidth(440);
  QTest::mousePress(&view, Qt::LeftButton, Qt::NoModifier, {220, 162});
  QTest::mouseMove(&view, {411, 162});
  QTest::mouseRelease(&view, Qt::LeftButton, Qt::NoModifier, {411, 162});
  VERIFY(b.value() == 200 && a.value() == 100);
  QWheelEvent wheel({280, 34}, {280, 162}, {}, {0, -120}, Qt::NoButton,
                    Qt::NoModifier, Qt::NoScrollPhase, false);
  QCoreApplication::sendEvent(&b.item, &wheel);
  VERIFY(b.value() == 199);
  view.resize(440, 340);
  b.item.setHeight(194);
  QTest::mouseClick(&view, Qt::LeftButton, Qt::NoModifier, {90, 278});
  auto query = [&](auto q) { return b.item.inputMethodQuery(q); };
  VERIFY(query(Qt::ImEnabled).toBool());
  QTest::keyClick(&view, Qt::Key_A);
  QTest::keyClick(&view, Qt::Key_Space);
  auto value = [&] { return query(Qt::ImSurroundingText).toString(); };
  VERIFY(value() == "a ");
  const auto caret = query(Qt::ImCursorRectangle).toRectF();
  QInputMethodEvent mark("e", {{QInputMethodEvent::Cursor, 1, 1, {}}});
  QCoreApplication::sendEvent(&b.item, &mark);
  VERIFY(value() == "a " &&
         query(Qt::ImCursorRectangle).toRectF().x() > caret.x());
  QInputMethodEvent commit;
  commit.setCommitString(QStringLiteral("🌊e\u0301"));
  QCoreApplication::sendEvent(&b.item, &commit);
  VERIFY(query(Qt::ImCursorPosition).toInt() == 6);
  QTest::keyClick(&view, Qt::Key_Backspace);
  VERIFY(value() == QStringLiteral("a 🌊"));
  QTest::keyClick(&view, Qt::Key_Left, Qt::ShiftModifier);
  VERIFY(query(Qt::ImCurrentSelection).toString() == QStringLiteral("🌊"));
  VERIFY(query(Qt::ImAnchorPosition).toInt() == 4 &&
         query(Qt::ImCursorPosition).toInt() == 2);
  QTest::keyClick(&view, Qt::Key_X, Qt::ControlModifier);
  VERIFY(value() == "a ");
  QTest::keyClick(&view, Qt::Key_V, Qt::ControlModifier);
  VERIFY(value() == QStringLiteral("a 🌊"));
  commit.setCommitString("sea", -2, 2);
  QCoreApplication::sendEvent(&b.item, &commit);
  VERIFY(value() == "a sea");
  auto *root = QAccessible::queryAccessibleInterface(&view);
  VERIFY(root && root->childCount() == 5);
  auto *slider = root->child(2), *mute = root->child(3), *name = root->child(4);
  VERIFY(slider && slider->role() == QAccessible::Slider &&
         slider->valueInterface());
  VERIFY(slider->text(QAccessible::Name) == "Volume" &&
         slider->parent() == root);
  slider->valueInterface()->setCurrentValue(142);
  VERIFY(b.value() == 142 && a.value() == 100);
  VERIFY(mute && mute->role() == QAccessible::CheckBox &&
         mute->actionInterface());
  mute->actionInterface()->doAction(QAccessibleActionInterface::toggleAction());
  VERIFY(b.value() == 0 && mute->state().checked);
  VERIFY(name && name->state().focused &&
         name->text(QAccessible::Name) == "Clip name");
  VERIFY(name->rect().contains(view.mapToGlobal(QPoint(90, 278))));
  auto *text = name->textInterface();
  VERIFY(text && name->editableTextInterface() && text->text(0, -1) == value());
  VERIFY(text->characterRect(2).width() > 1 &&
         text->offsetAtPoint(text->characterRect(2).topLeft() + QPoint(1, 1)) ==
             2);
  text->setSelection(0, 2, 5);
  VERIFY(query(Qt::ImCurrentSelection).toString() == "sea");
  name->editableTextInterface()->replaceText(2, 5, "lake");
  VERIFY(value() == "a lake" && text->cursorPosition() == 6);
  QCoreApplication::sendEvent(&b.item, &mark);
  slider->actionInterface()->doAction(
      QAccessibleActionInterface::setFocusAction());
  VERIFY(!query(Qt::ImEnabled).toBool() && slider->state().focused);
  name->actionInterface()->doAction(
      QAccessibleActionInterface::setFocusAction());
  VERIFY(value() == "a lake" && name->state().focused);
  QTest::keyClick(&view, Qt::Key_Home);
  QTest::keyClick(&view, Qt::Key_Delete);
  VERIFY(value() == " lake");
  QTest::keyClick(&view, Qt::Key_End);
  QTest::keyClick(&view, Qt::Key_A, Qt::ControlModifier);
  VERIFY(query(Qt::ImCurrentSelection).toString() == " lake");
  QTest::keyClick(&view, Qt::Key_B);
  VERIFY(value() == "b" && b.item.editingText());
  b.item.setHeight(128);
  VERIFY(root->childCount() == 4 && !query(Qt::ImEnabled).toBool());
  b.item.setWidth(0);
  VERIFY(root->childCount() == 2);
  b.item.setWidth(440);
  VERIFY(root->childCount() == 4);
  VERIFY(!b.item.editingText());
  b.item.forceActiveFocus();
  b.item.setVerticalSteps(false);
  auto original = b.value();
  QTest::keyClick(&view, Qt::Key_Up);
  VERIFY(b.value() == original);
  // A second panel schema exercises the same host without a second input path.
  unsigned triggered = 0;
  bool expanded = false;
  auto schema = [&] {
    QList<FormaItem::Control> out;
    for (auto role :
         {QAccessible::Button, QAccessible::RadioButton, QAccessible::ComboBox,
          QAccessible::MenuItem, QAccessible::ListItem, QAccessible::Slider}) {
      auto id = unsigned(10 + out.size());
      FormaItem::Control c{id,
                           role,
                           {0., double(id - 10) * 20, 200., 20.},
                           QString::number(id),
                           false,
                           true};
      c.selected = id == 11 || id == 14;
      c.expanded = id == 12 && expanded;
      c.increment = 10;
      c.maximum = 200;
      c.value = 83;
      if (id == 12) {
        c.contents = "Custom size";
        c.description = "Size limit";
        if (!expanded)
          c.validation = "Enter 1 to 4000 MB.";
      }
      out.append(c);
    }
    return out;
  };
  b.item.setBridge(engine, schema,
                   [&](unsigned id, auto op, int a, int, const QString &) {
                     if (op == FormaItem::SetValue)
                       triggered = unsigned(a);
                     else if (op == FormaItem::Trigger) {
                       triggered = id;
                       if (id == 12)
                         expanded = !expanded;
                     }
                     return true;
                   });
  VERIFY(root->childCount() == 8);
  auto *choice = root->child(3), *combo = root->child(4);
  VERIFY(choice->state().selected && choice->state().checked);
  VERIFY(combo->state().collapsed && combo->state().hasPopup &&
         combo->text(QAccessible::Description) == "Enter 1 to 4000 MB.");
  combo->actionInterface()->doAction(
      QAccessibleActionInterface::showMenuAction());
  VERIFY(triggered == 12 && combo->state().expanded &&
         combo->text(QAccessible::Description) == "Size limit");
  for (int i : {2, 3, 5, 6}) {
    root->child(i)->actionInterface()->doAction(
        QAccessibleActionInterface::pressAction());
    VERIFY(triggered == unsigned(i + 8));
  }
  auto *gain = root->child(7);
  VERIFY(gain->valueInterface()->minimumStepSize().toInt() == 10);
  gain->actionInterface()->doAction(
      QAccessibleActionInterface::increaseAction());
  VERIFY(triggered == 93);
  gain->valueInterface()->setCurrentValue(77);
  VERIFY(triggered == 77);
  printf("Qt %s at %.2fx: input, focus, resize, idle, IME, clipboard and "
         "accessibility passed\n",
         qVersion(), view.devicePixelRatio());
}
