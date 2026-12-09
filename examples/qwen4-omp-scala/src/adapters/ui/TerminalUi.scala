package adapters.ui

import com.googlecode.lanterna.input.{KeyType, KeyStroke}
import com.googlecode.lanterna.screen.TerminalScreen
import com.googlecode.lanterna.terminal.DefaultTerminalFactory

import application.ListTasksUseCase
import domain.TaskItem

/** Pure key-handling rule extracted from the render loop so it is unit-testable without a terminal. */
enum KeyAction:
  case Continue, Quit

object KeyMapping:
  def actionFor(stroke: KeyStroke): KeyAction =
    if stroke == null then KeyAction.Quit // terminal disconnected / input stream closed
    else
      stroke.getKeyType match
        case KeyType.Escape => KeyAction.Quit
        case KeyType.Character if stroke.getCharacter == 'q' => KeyAction.Quit
        case _ => KeyAction.Continue

/** Driving adapter: Lanterna-based terminal UI that lists tasks and exits on q or Esc. */
final class TerminalUi(listTasks: ListTasksUseCase):

  def run(): Unit =
    val screen = new TerminalScreen(new DefaultTerminalFactory().createTerminal())
    try
      screen.startScreen()
      var running = true
      while running do
        render(screen)
        screen.refresh()
        running = KeyMapping.actionFor(screen.readInput()) != KeyAction.Quit
      screen.stopScreen()
    finally screen.close()

  private def render(screen: TerminalScreen): Unit =
    val graphics = screen.newTextGraphics()
    val size = screen.getTerminalSize
    val tasks = listTasks.listTasks()

    graphics.putString(0, 0, "Tasks")
    var row = 2
    if tasks.isEmpty then
      putWithinBounds(graphics, size, 0, row, "(no tasks)")
      row += 1
    else
      for task <- tasks do
        putWithinBounds(graphics, size, 0, row, s"${task.id}. ${task.name}")
        row += 1
    putWithinBounds(graphics, size, 0, math.max(row + 1, size.getRows - 1), "Press q or Esc to quit")

  /** Guard against terminals too small to show every line; drawing past the edge would throw. */
  private def putWithinBounds(
      graphics: com.googlecode.lanterna.graphics.TextGraphics,
      size: com.googlecode.lanterna.TerminalSize,
      x: Int, y: Int, text: String
  ): Unit =
    if y >= 0 && y < size.getRows then graphics.putString(x, y, text)
