#include "../forma_item.h"
#include <QtGui/QGuiApplication>
#include <QtGui/QPainter>
#include <QtQuick/QQuickWindow>
#include <QtTest/QTest>
#include <limits>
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
  int pageSteps = 10;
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
            c.pageSteps = pageSteps;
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

// Model-driven, passive controls own their input in QML. Simulate a resize
// and both press edges in a single event loop turn on the same item.
static int checkDemand() {
  QQuickWindow view, second;
  for (auto *window : {&view, &second}) {
    window->resize(440, 256);
    window->show();
    VERIFY(QTest::qWaitForWindowExposed(window));
  }
  auto counts = [&] { return FormaItem::windowStats(&view); };
  bool down = false, moving = false, valid = true;
  QList<bool> poses;
  QList<float> dt;
  QImage storage;
  auto render = [&](int w, int h, float, float elapsed) -> FormaItem::Frame {
    poses.append(down);
    dt.append(elapsed);
    if (!valid)
      return {};
    storage = QImage(w, h, QImage::Format_RGBA8888_Premultiplied);
    storage.fill(down ? Qt::red : Qt::blue);
    return {storage.constBits(), moving};
  };
  auto ignore = [](auto, float, float, float) { return false; };
  {
    FormaItem face(view.contentItem(), render, ignore);
    face.setSize({300, 48});
    face.ensurePolished();
    const auto start = counts();
    VERIFY(start.snapshots == 1 && start.renders == 1);
    VERIFY(start.snapshotBytes == storage.sizeInBytes());
    for (int i = 0; i < 100; ++i) {
      face.setWidth(301 + i % 2);
      face.setHeight(49 + i % 2);
    }
    face.ensurePolished();
    const auto resized = counts();
    VERIFY(resized.renders == start.renders + 1);
    VERIFY(resized.coalescedLayouts == start.coalescedLayouts + 199);
    for (int i = 0; i < 100; ++i)
      face.redraw();
    const auto same = counts();
    VERIFY(same.unchanged == resized.unchanged + 100);
    VERIFY(same.bytesCopied == resized.bytesCopied);
    VERIFY(same.paintRequests == resized.paintRequests);
    for (int i = 0; i < 100; ++i) {
      face.setWidth(303 + i % 2);
      face.polish();
      down = true;
      face.redraw();
      down = false;
      face.redraw();
      face.ensurePolished();
      VERIFY(!poses.last() && poses.at(poses.size() - 2));
    }
    const auto edges = counts();
    VERIFY(edges.renders == same.renders + 200);
    VERIFY(edges.paintRequests == same.paintRequests + 200);
    VERIFY(edges.skippedPolishes == same.skippedPolishes + 100);
    VERIFY(edges.snapshots == 1 &&
           edges.snapshotBytes == storage.sizeInBytes());
    printf("Qt demand: %llu renders, %llu paints requested, %llu bytes copied "
           "for 100 resize/press/release cycles\n",
           edges.renders - same.renders,
           edges.paintRequests - same.paintRequests,
           edges.bytesCopied - same.bytesCopied);

    // A real model change after an immediate edge still reaches the scene.
    face.redraw();
    down = true;
    face.polish();
    face.ensurePolished();
    VERIFY(poses.last() && counts().renders == edges.renders + 2);
    for (auto visibility : {QWindow::Minimized, QWindow::Hidden}) {
      moving = true;
      face.redraw();
      VERIFY(face.animating());
      view.setVisibility(visibility);
      VERIFY(!face.animating());
      const auto paused = counts();
      VERIFY(paused.snapshots == 0 && paused.snapshotBytes == 0);
      face.redraw();
      face.polish();
      QTest::qWait(60);
      VERIFY(counts().renders == paused.renders &&
             counts().timerTicks == paused.timerTicks);
      moving = false;
      view.showNormal();
      VERIFY(
          QTest::qWaitFor([&] { return counts().renders > paused.renders; }));
      VERIFY(dt.at(paused.renders) == 0 && counts().snapshots == 1);
    }
    {
      FormaItem another(view.contentItem(), render, ignore);
      another.setSize({16, 16});
      another.ensurePolished();
      VERIFY(counts().snapshots == 2);
      VERIFY(counts().peakSnapshotBytes >= counts().snapshotBytes);
      another.setParentItem(second.contentItem());
      another.ensurePolished();
      VERIFY(counts().snapshots == 1);
      VERIFY(FormaItem::windowStats(&second).snapshots == 1);
    }
    VERIFY(FormaItem::windowStats(&second).snapshotBytes == 0);
    const auto live = counts();
    face.setVisible(false);
    VERIFY(counts().snapshots == 0 && counts().snapshotBytes == 0);
    valid = false;
    face.setVisible(true);
    face.ensurePolished();
    face.redraw();
    VERIFY(counts().paintRequests == live.paintRequests + 1);
    VERIFY(counts().snapshots == 0 && counts().snapshotBytes == 0);
  }
  VERIFY(counts().snapshots == 0 && counts().snapshotBytes == 0);
  return 0;
}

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
  if (qEnvironmentVariableIsSet("FORMA_QT_IDLE_CHECK")) {
    QTest::qWait(2000);
    const auto settled = FormaItem::windowStats(&view);
    QTest::qWait(60000);
    const auto idle = FormaItem::windowStats(&view);
    VERIFY(idle.timerTicks == settled.timerTicks &&
           idle.renders == settled.renders);
    VERIFY(idle.paintRequests == settled.paintRequests);
    printf("Qt 60 s idle: zero animation ticks, renders and paint requests\n");
  }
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
  QTest::keyClick(&view, Qt::Key_Left);
  VERIFY(b.value() == 199 && a.value() == 100);
  QTest::keyClick(&view, Qt::Key_Home);
  VERIFY(b.value() == 0);
  QTest::keyClick(&view, Qt::Key_End);
  VERIFY(b.value() == 200);
  QTest::keyClick(&view, Qt::Key_PageDown);
  VERIFY(b.value() == 190);
  b.pageSteps = 25;
  b.item.redraw();
  QTest::keyClick(&view, Qt::Key_PageDown);
  VERIFY(b.value() == 165);
  QTest::keyClick(&view, Qt::Key_PageUp);
  VERIFY(b.value() == 190);
  QTest::keyClick(&view, Qt::Key_PageUp);
  VERIFY(b.value() == 200);
  b.pageSteps = 0;
  b.item.redraw();
  QKeyEvent page(QEvent::KeyPress, Qt::Key_PageDown, Qt::NoModifier);
  QCoreApplication::sendEvent(&b.item, &page);
  VERIFY(!page.isAccepted() && b.value() == 200);
  b.pageSteps = 10;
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
  for (int level : {83, 100}) {
    slider->valueInterface()->setCurrentValue(level);
    slider->actionInterface()->doAction(
        QAccessibleActionInterface::increaseAction());
    VERIFY(b.value() == level + 1);
  }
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
  for (bool hide : {false, true}) {
    QCoreApplication::sendEvent(&b.item, &mark);
    if (hide)
      b.item.setVisible(false);
    else
      b.item.setEnabled(false);
    VERIFY(!b.item.editingText() && !query(Qt::ImEnabled).toBool());
    VERIFY(!name->state().focused);
    name->editableTextInterface()->replaceText(0, 1, "ignored");
    slider->valueInterface()->setCurrentValue(123);
    VERIFY(b.value() == 0);
    b.item.setEnabled(true);
    b.item.setVisible(true);
    name->actionInterface()->doAction(
        QAccessibleActionInterface::setFocusAction());
    VERIFY(value() == "b" && b.item.editingText());
  }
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
  unsigned selected = 11;
  int position = 61250;
  bool expanded = false;
  auto schema = [&] {
    QList<FormaItem::Control> out;
    for (auto role :
         {QAccessible::Button, QAccessible::RadioButton, QAccessible::ComboBox,
          QAccessible::MenuItem, QAccessible::ListItem, QAccessible::Slider,
          QAccessible::RadioButton, QAccessible::Slider}) {
      auto id = unsigned(10 + out.size());
      FormaItem::Control c{id,
                           role,
                           {0., double(id - 10) * 20, 200., 20.},
                           QString::number(id),
                           false,
                           true};
      c.selected = id == selected || (id == 14 && selected == 11);
      c.expanded = id == 12 && expanded;
      c.increment = 10;
      c.maximum = 200;
      c.value = 83;
      if (id == 12) {
        c.contents = "Custom size";
        c.description = "Size limit";
        if (!expanded)
          c.validation = "Enter 1 to 4000 MB.";
      } else if (id == 17) {
        c.name = "Position";
        c.ticksPerUnit = 1000;
        c.value = position;
        c.maximum = 90000;
        if (position == 61250)
          c.valueText = "1 minute 1.25 seconds";
      }
      out.append(c);
    }
    return out;
  };
  b.item.setBridge(engine, schema,
                   [&](unsigned id, auto op, int a, int, const QString &) {
                     if (op == FormaItem::SetValue && id == 17)
                       position = a;
                     else if (op == FormaItem::SetValue)
                       triggered = unsigned(a);
                     else if (op == FormaItem::Trigger) {
                       triggered = id;
                       if (id == 12)
                         expanded = !expanded;
                       if (id == 11 || id == 16)
                         selected = id;
                     }
                     return true;
                   });
  VERIFY(root->childCount() == 10);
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

  // Observe both sides of a radio change, alongside a selectable row.
  static QHash<QAccessibleInterface *, QAccessible::State> changed;
  static QVariant spoken;
  auto previous = QAccessible::installUpdateHandler([](QAccessibleEvent *e) {
    if (e->type() == QAccessible::StateChanged)
      changed[e->accessibleInterface()] =
          static_cast<QAccessibleStateChangeEvent *>(e)->changedStates();
    if (e->type() == QAccessible::ValueChanged)
      spoken = static_cast<QAccessibleValueChangeEvent *>(e)->value();
  });
  auto *other = root->child(8), *row = root->child(6);
  other->actionInterface()->doAction(QAccessibleActionInterface::pressAction());
  VERIFY(!choice->state().checked && !choice->state().selected);
  VERIFY(other->state().checked && other->state().selected);
  for (auto *radio : {choice, other})
    VERIFY(changed[radio].selected && changed[radio].checked);
  VERIFY(changed[row].selected && !changed[row].checked);

  auto *seek = root->child(9);
  auto *range = seek->valueInterface();
  VERIFY(range && range->minimumStepSize().toDouble() == 0.01);
  VERIFY(range->minimumValue().toDouble() == 0 &&
         range->maximumValue().toDouble() == 90);
  VERIFY(range->currentValue().toDouble() == 61.25 &&
         seek->text(QAccessible::Value) == "1 minute 1.25 seconds");
  seek->actionInterface()->doAction(
      QAccessibleActionInterface::increaseAction());
  VERIFY(position == 61260 && spoken.toDouble() == 61.26);
  VERIFY(seek->text(QAccessible::Value) == "61.26");
  range->setCurrentValue(42.3799);
  VERIFY(position == 42380 && range->currentValue().toDouble() == 42.38);
  range->setCurrentValue(std::numeric_limits<double>::quiet_NaN());
  range->setCurrentValue(std::numeric_limits<double>::infinity());
  range->setCurrentValue(QStringLiteral("not a number"));
  VERIFY(position == 42380);
  range->setCurrentValue(-2.1);
  VERIFY(position == 0);
  range->setCurrentValue(90.01);
  VERIFY(position == 90000);
  QAccessible::installUpdateHandler(previous);

  // A panel without accessibility proxies can defer layout until scene sync.
  // Keep the pixels constant even as the pressed state and callbacks change.
  QImage storage;
  QList<bool> poses, status, animating;
  QList<float> deltas;
  bool down = false, valid = true, moving = false;
  FormaItem face(
      view.contentItem(),
      [&](int w, int h, float, float delta) -> FormaItem::Frame {
        poses.append(down);
        deltas.append(delta);
        if (!valid)
          return {};
        storage = QImage(w, h, QImage::Format_RGBA8888_Premultiplied);
        storage.fill(Qt::red);
        return {storage.constBits(), moving};
      },
      [&](auto kind, float, float, float) {
        if (kind != FormaItem::Press && kind != FormaItem::Release)
          return false;
        down = kind == FormaItem::Press;
        return true;
      });
  face.setZ(10);
  face.setSize({80, 48});
  face.setFrameStatus([&](bool ok) {
    status.append(ok);
    animating.append(face.animating());
  });
  face.setWidth(100);
  face.setHeight(60);
  face.polish();
  face.polish();
  VERIFY(poses.isEmpty());
  VERIFY(QTest::qWaitFor([&] { return !poses.isEmpty(); }));
  VERIFY(poses.size() == 1 && status.size() == 1 && status.last());
  VERIFY(storage.size() == QSize(qRound(100 * view.effectiveDevicePixelRatio()),
                                 qRound(60 * view.effectiveDevicePixelRatio())));
  storage.fill(Qt::blue);
  QImage snapshot(100, 60, QImage::Format_RGB32);
  QPainter painter(&snapshot);
  face.paint(&painter);
  painter.end();
  VERIFY(snapshot.pixelColor(10, 10) == QColor(Qt::red));

  QTest::mouseClick(&view, Qt::LeftButton, Qt::NoModifier, {10, 10});
  VERIFY(poses.size() == 3 && poses.at(1) && !poses.at(2));
  VERIFY(status.size() == 3 && status.at(1) && status.at(2));
  moving = true;
  face.setAnimationInterval(20);
  face.redraw();
  VERIFY(face.animating());
  face.setVisible(false);
  VERIFY(!face.animating());
  const auto paused = poses.size();
  QTest::qWait(60);
  VERIFY(poses.size() == paused);
  moving = false;
  face.setVisible(true);
  VERIFY(QTest::qWaitFor([&] { return poses.size() > paused; }));
  // Reactivation under the pointer can deliver hover and polish in one
  // event loop. Only the first frame after the pause starts at zero.
  VERIFY(deltas.at(paused) == 0 && status.at(paused) &&
         !animating.at(paused) && !face.animating());
  valid = false;
  face.redraw();
  VERIFY(!status.last() && !face.animating());
  valid = true;
  face.redraw();
  VERIFY(status.last());
  face.setWidth(0);
  VERIFY(!status.last());
  face.setWidth(.01);
  face.redraw();
  VERIFY(!status.last());
  // Restore a paintable size before the next fixture pumps Qt's event loop.
  // A positive width rounding to zero has no software paint device.
  face.setWidth(100);
  face.ensurePolished();
  VERIFY(status.last());
  VERIFY(checkDemand() == 0);
  printf("Qt %s at %.2fx: input, focus, resize, idle, IME, clipboard, "
         "accessibility, frame scheduling and fallback passed\n",
         qVersion(), view.devicePixelRatio());
}
