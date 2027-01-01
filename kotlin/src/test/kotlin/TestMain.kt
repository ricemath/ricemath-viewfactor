import com.ricemath.viewfactor.kotlin.ErrorKind
import com.ricemath.viewfactor.kotlin.MeasuredResult
import com.ricemath.viewfactor.kotlin.ViewFactorException
import com.ricemath.viewfactor.kotlin.measured
import com.ricemath.viewfactor.kotlin.parallelRectangles
import com.ricemath.viewfactor.kotlin.polygonViewFactor
import java.io.File
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.util.Locale

/** Tests of the Kotlin package. Run with the name of a test: coverage, replay, errors or page. */
private val facade: Class<*> = Class.forName("com.ricemath.viewfactor.kotlin.ViewFactorFunctions")

private fun fail(message: String): Nothing = throw AssertionError(message)

private fun check(ok: Boolean, message: () -> String) {
    if (!ok) fail(message())
}

private fun camel(snake: String): String {
    val p = snake.split("_")
    return p[0] + p.drop(1).joinToString("") { it.replaceFirstChar { c -> c.uppercase() } }
}

private fun num(s: String): Double = when (val t = s.lowercase(Locale.ROOT)) {
    "inf", "+inf", "infinity" -> Double.POSITIVE_INFINITY
    "-inf", "-infinity" -> Double.NEGATIVE_INFINITY
    "nan" -> Double.NaN
    else -> t.toDouble()
}

private fun sourceText(): String =
    File("kotlin/src/main/kotlin/com/ricemath/viewfactor/kotlin").listFiles()!!
        .filter { it.name.endsWith(".kt") }.sortedBy { it.name }.joinToString("\n") { it.readText() }

private fun headerNames(): List<String> {
    val names = sortedSetOf<String>()
    val re = Regex("\\b(rm_viewfactor_[a-z0-9_]+)\\(")
    File("capi/include").listFiles()!!.filter { it.name.matches(Regex("ricemath_viewfactor.*\\.h")) }
        .forEach { f -> re.findAll(f.readText()).forEach { names.add(it.groupValues[1]) } }
    return names.toList()
}

private fun coverage() {
    val names = headerNames()
    check(names.isNotEmpty()) { "no function found in the C headers" }
    val source = sourceText()
    val listed = File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }
        .map { line ->
            val cells = line.split("\t")
            check(cells.size == 2 && cells[1].isNotBlank()) { "bad line in not-in-this-package.tsv: $line" }
            cells[0]
        }.toSet()
    val missing = names.filter { "`$it`" !in source && it !in listed }
    check(missing.isEmpty()) { "no Kotlin call and no line in not-in-this-package.tsv for: $missing" }
    val unknown = listed.filter { it !in names }
    check(unknown.isEmpty()) { "not-in-this-package.tsv names a function that is not in the headers: $unknown" }
    val both = listed.filter { "`$it`" in source }
    check(both.isEmpty()) { "listed as absent, but a wrapper has it: $both" }
    println("coverage ok: ${names.size} header functions checked")
}

private fun find(name: String, single: Boolean): Method? =
    facade.declaredMethods.firstOrNull { m ->
        val first = m.parameterTypes.firstOrNull()
        m.name == name && first != null && m.returnType != MeasuredResult::class.java &&
            m.parameterTypes.any {
                it == Float::class.javaPrimitiveType || it == FloatArray::class.java ||
                    it == com.ricemath.viewfactor.kotlin.RectF32::class.java
            } == single
    }

private fun arguments(m: Method, v: List<Double>, single: Boolean): Array<Any> {
    val types = m.parameterTypes
    val f = { i: Int -> v[i].toFloat() }
    return when {
        types[0] == DoubleArray::class.java -> arrayOf(v.toDoubleArray())
        types[0] == FloatArray::class.java -> arrayOf(FloatArray(v.size) { f(it) })
        types[0] == com.ricemath.viewfactor.kotlin.Rect::class.java -> arrayOf(
            com.ricemath.viewfactor.kotlin.Rect(v[0], v[1], v[2], v[3]),
            com.ricemath.viewfactor.kotlin.Rect(v[4], v[5], v[6], v[7]), v[8])
        types[0] == com.ricemath.viewfactor.kotlin.RectF32::class.java -> arrayOf(
            com.ricemath.viewfactor.kotlin.RectF32(f(0), f(1), f(2), f(3)),
            com.ricemath.viewfactor.kotlin.RectF32(f(4), f(5), f(6), f(7)), f(8))
        else -> Array(v.size) { i -> if (single) f(i) else v[i] }
    }
}

private fun replayFile(file: String, single: Boolean, seen: MutableSet<String>): Int {
    val eps = Math.scalb(1.0, if (single) -23 else -52)
    var header: List<String>? = null
    var rows = 0
    for (line in File(file).readLines()) {
        if (line.isEmpty() || line.startsWith("#")) continue
        val cells = line.split("\t")
        val h = header
        if (h == null) { header = cells; continue }
        fun cell(n: String) = cells[h.indexOf(n)]
        val function = cell("function")
        val values = (1..9).map { cell("a$it") }.filter { it != "-" }.map { num(it) }
        val m = find(camel(function), single)
        check(m != null) { "$file: no Kotlin function for $function" }
        m!!
        rows++
        seen.add(m.name)
        val where = "$file $function $values"
        var result: Any? = null
        var thrown: ViewFactorException? = null
        try {
            result = m.invoke(null, *arguments(m, values, single))
        } catch (e: InvocationTargetException) {
            thrown = e.cause as? ViewFactorException ?: throw e
        }
        val error = cell("error")
        if (error != "-") {
            var good = thrown != null
            if (good && error == "NoValue") good = thrown!!.kind() == ErrorKind.NO_VALUE
            else if (good && error.startsWith("InvalidInput:")) {
                good = thrown!!.kind() == ErrorKind.INVALID_INPUT &&
                    thrown.field() == error.removePrefix("InvalidInput:")
            }
            check(good) { "$where: expected $error, got $thrown" }
            continue
        }
        check(thrown == null) { "$where: unexpected $thrown" }
        val y = (result as Number).toDouble()
        val o = num(cell("o"))
        val bound = num(cell("k")) * eps * num(cell("scale"))
        check(Math.abs(y - o) <= bound && !y.isNaN()) { "$where: got $y oracle $o bound $bound" }
        val x = cell("x")
        if (x != "-") {
            val xv = num(x)
            check(Math.abs(y - xv) <= bound + Math.abs(xv - o)) { "$where: route X disagreement" }
        }
    }
    return rows
}

private fun replay() {
    polygonReplay()
    val seen = mutableSetOf<String>()
    seen.add("polygonViewFactor")
    var rows = replayFile("tests/fixtures/values.tsv", false, seen)
    rows += replayFile("tests/fixtures/values_f32.tsv", true, seen)
    check(rows > 1000) { "rows replayed: $rows" }
    val plain = facade.declaredMethods.filter { m ->
        m.returnType != MeasuredResult::class.java && !m.name.endsWith("Propagate") &&
            m.parameterTypes.none { it == com.ricemath.viewfactor.kotlin.Measured::class.java }
    }.map { it.name }.toSortedSet()
    for (name in plain - seen) {
        println("no replay data: $name (the oracle fixtures have no row for this function)")
    }
    println("replay ok: $rows rows")
}

/** Given oracle polygons, when both Kotlin forms run, then their results meet the bounds. */
private fun polygonReplay() {
    var rows = 0
    for (line in File("tests/fixtures/polygon.tsv").readLines()) {
        if (!line.startsWith("polygon_view_factor\t")) continue
        val cells = line.split("\t")
        val a = cells[3].split(" ").map { it.toDouble() }.toDoubleArray()
        val b = cells[4].split(" ").map { it.toDouble() }.toDoubleArray()
        val expected = cells[5].toDouble()
        val result = polygonViewFactor(a, b, 1e-8, 1e-10, 40, 2048)
        check(result.size == 5) { "polygon result size" }
        check(Math.abs(result[0] - expected) <= cells[2].toDouble()) { cells[1] }
        check(Math.abs(result[0] * result[2] - result[1] * result[3]) < 1e-10) {
            "polygon reciprocity ${cells[1]}"
        }
        // Disk oracle coordinates are f64; replay other shapes after float rounding.
        if (cells[1] != "disk64") {
            val single = polygonViewFactor(a.map { it.toFloat() }.toFloatArray(),
                b.map { it.toFloat() }.toFloatArray(), 1e-4f, 1e-5f, 40, 2048)
            check(single.size == 5 && Math.abs(single[0] - expected) < 1e-4) {
                "single polygon ${cells[1]}"
            }
        }
        rows++
    }
    check(rows == 22) { "polygon replay count: $rows" }
    println("polygon replay ok: $rows rows, both precisions")
}

private fun errors() {
    check(parallelRectangles(1.0, 1.0, 1.0) > 0.19) { "plain value" }
    try {
        parallelRectangles(a = -1.0, b = 1.0, c = 1.0)
        fail("no error for a negative side")
    } catch (e: ViewFactorException) {
        check(e.kind() == ErrorKind.INVALID_INPUT) { "kind ${e.kind()}" }
        check(e.field() == "a") { "field ${e.field()}" }
    }
    val r = parallelRectangles(measured(1.0, 0.01), measured(1.0, 0.01), measured(1.0))
    check(r.isAvailable() && r.stdDev() > 0.0) { "uncertain result" }
    check(r.value() == parallelRectangles(1.0, 1.0, 1.0)) { "same value for the measured call" }
    try {
        measured(1.0, -1.0)
        fail("no error for a negative standard deviation")
    } catch (e: ViewFactorException) {
        check(e.kind() == ErrorKind.INVALID_INPUT) { "kind ${e.kind()}" }
    }
    println("errors ok")
}

private fun page() {
    val page = File("kotlin/README.md").readText()
    check("<!-- package: in preparation -->" !in page) { "the page still says: in preparation" }
    check("## Release notes" in page) { "no Release notes" }
    val source = File("kotlin/src/main/kotlin/com/ricemath/viewfactor/kotlin/ViewFactorFunctions.kt").readText()
    val names = Regex("(?m)^fun (\\w+)\\(").findAll(source).map { it.groupValues[1] }.toSortedSet()
    check(names.isNotEmpty()) { "no function in the wrapper" }
    for (n in names) check("| `$n` |" in page) { "the table of the page has no line for $n" }
    for (c in File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }) {
        check("`${c.split("\t")[0]}`" in page) { "the page does not list $c" }
    }
    println("page ok: ${names.size} functions in the table")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> fail("name a test: coverage, replay, errors or page")
    }
}
