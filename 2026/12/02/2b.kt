import java.io.File

fun main() {
    val prog = File("input.txt").readText().trim()
    val lost = prog.maxOfOrNull { "rvbgyo".indexOf(it) } ?: 0
    println(6 * prog.length - lost)
}