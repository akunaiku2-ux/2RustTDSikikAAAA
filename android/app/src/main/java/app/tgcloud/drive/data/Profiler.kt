package app.tgcloud.drive.data

/**
 * Records wall-clock sections in the order they finish.
 *
 * Deliberately allocation-light: one `HashMap` of in-flight sections and one
 * list of completed ones, so it can sit on the refresh path.
 */
class Profiler {

    private val started = HashMap<String, Long>()
    private val sections = mutableListOf<Pair<String, Long>>()

    /** Starts (or restarts) the timer for [name]. */
    fun start(name: String) {
        started[name] = System.nanoTime()
    }

    /** Stops the timer for [name]; a section that was never started is ignored. */
    fun end(name: String) {
        val begin = started.remove(name) ?: return
        sections += name to (System.nanoTime() - begin) / NANOS_PER_MILLI
    }

    /** `name=12ms` pairs in completion order. */
    fun report(): String = sections.joinToString(separator = ", ") { (name, millis) ->
        "$name=${millis}ms"
    }

    /** Forgets every section. */
    fun reset() {
        started.clear()
        sections.clear()
    }

    companion object {
        private const val NANOS_PER_MILLI = 1_000_000L

        /** Runs [block] inside a section named [name] on [profiler]. */
        inline fun <T> timed(name: String, profiler: Profiler?, block: () -> T): T {
            if (profiler == null) {
                return block()
            }
            profiler.start(name)
            try {
                return block()
            } finally {
                profiler.end(name)
            }
        }
    }
}
