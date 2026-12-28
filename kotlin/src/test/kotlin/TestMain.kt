package com.ricemath.paraxial.kotlin

import java.io.File
import java.lang.reflect.Method
import java.lang.reflect.Modifier

/** Test programs of the Kotlin package. The first argument names the test: coverage, replay, errors or page. */
private val failures = mutableListOf<String>()
private var checks = 0

private fun check(ok: Boolean, message: String) {
    checks++
    if (!ok) failures.add(message)
}

private fun read(relative: String): String =
    File(System.getProperty("ricemath.root", "."), relative).readText()

private fun number(text: String): Double = when (text) {
    "inf", "+inf", "Infinity" -> Double.POSITIVE_INFINITY
    "-inf", "-Infinity" -> Double.NEGATIVE_INFINITY
    "nan", "NaN" -> Double.NaN
    else -> text.toDouble()
}

private fun numbers(text: String): DoubleArray =
    if (text == "-" || text.isEmpty()) DoubleArray(0) else text.split(";").map { number(it) }.toDoubleArray()

private fun camel(snake: String): String {
    val parts = snake.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar { c -> c.uppercase() } }
}

private fun publicMethods(type: Class<*>): List<Method> =
    type.declaredMethods.filter { Modifier.isPublic(it.modifiers) && !it.isSynthetic }

private fun isSingle(m: Method): Boolean =
    m.parameterTypes.any { it.simpleName.contains("float") || it.simpleName.contains("F32") }

private fun hasWrapper(c: String, plain: List<Method>, uncertain: List<Method>): Boolean {
    val base = c.removePrefix("rm_paraxial_")
    return when {
        base.endsWith("_propagate") ->
            uncertain.any { it.name == camel(base.removeSuffix("_propagate")) + "Propagate" }
        base.endsWith("_f32_u") -> false
        base.endsWith("_u") ->
            plain.any { it.name == camel(base.removeSuffix("_u")) && it.parameterTypes.any { t -> t == Measured::class.java } }
        else -> {
            val name = camel(base.removeSuffix("_f32"))
            plain.any { it.name == name && (isSingle(it) == base.endsWith("_f32") || name == "version") }
        }
    }
}

private fun coverage() {
    val plain = publicMethods(Paraxial::class.java)
    val uncertain = publicMethods(ParaxialUncertain::class.java)
    val listed = read("kotlin/not-in-this-package.tsv").lines()
        .filter { it.isNotBlank() && !it.startsWith("#") }
        .associate { line ->
            val f = line.split("\t")
            check(f.size == 2 && f[1].isNotBlank(), "not-in-this-package.tsv: a line needs a function, a tab and a reason: $line")
            f[0] to f.getOrElse(1) { "" }
        }
    val pattern = Regex("(?m)^(?:int32_t|const char \\*) ?\\*?(rm_paraxial_\\w+)\\(")
    val names = listOf("ricemath_paraxial.h", "ricemath_paraxial_uncertain.h")
        .flatMap { pattern.findAll(read("capi/include/$it")).map { m -> m.groupValues[1] }.toList() }
    check(names.isNotEmpty(), "the C headers have no function")
    for (c in names) {
        if (hasWrapper(c, plain, uncertain)) {
            check(!listed.containsKey(c), "$c has a Kotlin call and a line in not-in-this-package.tsv")
        } else {
            check(listed.containsKey(c), "$c has no Kotlin call and no line in kotlin/not-in-this-package.tsv")
        }
    }
    for (c in listed.keys) check(c in names, "not-in-this-package.tsv names $c, which is not in the C headers")
    println("coverage: ${names.size} functions of the headers read")
}

private fun checkError(at: String, want: String, e: ParaxialException?) {
    if (e == null) {
        check(false, "$at expected error $want")
    } else if (want == "NoValue") {
        check(e.kind() == ParaxialException.Kind.NO_VALUE, "$at expected NoValue, got ${e.message}")
    } else {
        val field = want.substring(want.indexOf(':') + 1)
        check(e.kind() == ParaxialException.Kind.INVALID_INPUT && e.field() == field, "$at expected $want, got ${e.message}")
    }
}

private fun replayFixtures(single: Boolean, rows: MutableMap<String, Int>) {
    val file = if (single) "tests/fixtures/values_f32.tsv" else "tests/fixtures/values.tsv"
    val eps = Math.scalb(1.0, if (single) -23 else -52)
    var header = true
    for (line in read(file).split("\n")) {
        if (line.startsWith("#") || line.isEmpty()) continue
        if (header) {
            header = false
            continue
        }
        val c = line.split("\t")
        val name = c[0]
        rows.merge(name, 1, Int::plus)
        val fields = Calls.FIELDS[name]
        if (fields == null) {
            check(false, "$file: unknown function $name")
            continue
        }
        val at = "$file $name ${c[1]} args=${c[2]}"
        var y: DoubleArray? = null
        var error: ParaxialException? = null
        try {
            y = Calls.call(name, numbers(c[2]), single)
        } catch (e: ParaxialException) {
            error = e
        }
        if (c[3] != "-") {
            checkError(at, c[3], error)
            continue
        }
        if (error != null || y == null) {
            check(false, "$at unexpected ${error?.message}")
            continue
        }
        val index = if (c[1] == "-") 0 else fields.indexOf(c[1])
        check(index >= 0 && index < y.size, "$at unknown variant")
        if (index < 0 || index >= y.size) continue
        val oracle = number(c[4])
        val bound = c[7].toDouble() * eps * number(c[6])
        check(Math.abs(y[index] - oracle) <= bound, "$at got ${y[index]} oracle $oracle bound $bound")
        if (c[8] != "-") {
            val x = numbers(c[8])[0]
            check(Math.abs(y[index] - x) <= bound + Math.abs(x - oracle), "$at got ${y[index]} route X $x")
        }
    }
}

private fun replayModes(rows: MutableMap<String, Int>) {
    var count = 0
    for (line in read("tests/data/modes.tsv").split("\n")) {
        if (line.isEmpty() || line[0] == '#') continue
        val f = line.split("\t")
        val bound = 256 * Math.ulp(1.0) * number(f[6])
        val y = try {
            Calls.call(f[0], numbers(f[1]), false)
        } catch (e: IllegalArgumentException) {
            check(false, "unknown function ${f[0]}: ${e.message}")
            continue
        }
        rows.merge(f[0], 1, Int::plus)
        val im = if (y.size > 1) y[1] else 0.0
        check(Math.abs(y[0] - number(f[2])) <= bound && Math.abs(im - number(f[3])) <= bound, line)
        count++
    }
    check(count >= 300, "mode rows replayed: $count")
    val d = Paraxial.hermiteGaussAmplitude(0, 0, 0.0, 0.0, 0.0, 0.001, 1e-6, 1.0)
    val s = Paraxial.hermiteGaussAmplitude(0, 0, 0f, 0f, 0f, 0.001f, 1e-6f, 1f)
    check(Math.abs(s.re() - d.re()) < 1e-3 * d.re() && s.im() == 0f, "the float form gives the double value")
}

private fun replay() {
    val rows = mutableMapOf<String, Int>()
    replayFixtures(false, rows)
    replayFixtures(true, rows)
    replayModes(rows)
    check(rows.size >= 25, "functions replayed: ${rows.size}")
    for (name in Calls.FIELDS.keys.sorted()) {
        if (name !in rows) println("replay: no data for $name: the data files have no row of this function")
    }
    println("replay: ${rows.size} functions have data")
}

private fun errors() {
    val e = runCatching { Paraxial.propagation(Double.NaN) }.exceptionOrNull() as? ParaxialException
    check(e != null, "NaN as a gap is not rejected")
    if (e != null) {
        check(e.kind() == ParaxialException.Kind.INVALID_INPUT, "kind ${e.kind()}")
        check(e.field() == "distance" && e.position() == 0, "field ${e.field()} position ${e.position()}")
    }
    val m = runCatching { Measured(1.0, -1.0) }.exceptionOrNull() as? ParaxialException
    check(m?.kind() == ParaxialException.Kind.INVALID_STD_DEV, "a negative standard deviation is not rejected")
    val named = Paraxial.rayleighRange(wavelength = 1e-6, waistRadius = 0.001)
    check(named == Paraxial.rayleighRange(0.001, 1e-6, 1.0), "the default index is 1.0")
    val single = Paraxial.thinLensImage(0.1f, 0.2f)
    check(Math.abs(single.distance() - 0.2f) < 1e-6f, "the float form of thinLensImage")
    val plain = Paraxial.thinLensImage(focalLength = 0.1, objectDistance = 0.2)
    val u = Paraxial.thinLensImage(Measured(0.1, 0.001), Measured(0.2, 0.002))
    check(plain.distance().toRawBits() == u.value(0).toRawBits(), "the uncertain value has the bits of the plain result")
    check(u.stdDev(0) > 0.0 && u.isAvailable(), "the uncertain result has a standard deviation")
    val p = ParaxialUncertain.thinLensImagePropagate(doubleArrayOf(0.1, 0.2), doubleArrayOf(0.001, 0.002), null)
    check(p.stdDev(0) == u.stdDev(0), "propagate with no correlation equals the Measured call")
}

private fun page() {
    val page = read("kotlin/README.md")
    check(!page.contains("<!-- package: in preparation -->"), "the page says that the package is in preparation")
    check(page.contains("```kotlin") && page.contains("## Release notes"), "the page has no example or no release notes")
    val table = page.substringAfter("<!-- function table begin").substringBefore("<!-- function table end")
    for ((type, owner) in listOf(Paraxial::class.java to "Paraxial", ParaxialUncertain::class.java to "ParaxialUncertain")) {
        for (name in publicMethods(type).map { it.name }.toSet()) {
            if (name == "version") continue
            check(table.contains("`$owner.$name(") || page.contains("$name("), "the page has no line for $owner.$name")
        }
    }
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("give one test name: coverage, replay, errors or page")
    }
    println("${args[0]}: $checks checks, ${failures.size} failures")
    if (failures.isNotEmpty()) throw IllegalStateException(failures.take(40).joinToString("\n"))
}
