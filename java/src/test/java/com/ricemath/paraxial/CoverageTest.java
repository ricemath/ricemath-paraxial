package com.ricemath.paraxial;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.HashSet;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Lists the functions of capi/include/ricemath_paraxial.h. Each one needs a Java method (f64 and f32 form)
 * or a line "Not callable from Java:" in java/README.md that names it. Each method needs a section in the README.
 */
public final class CoverageTest {
    private CoverageTest() {
    }

    private static String camel(String snake) {
        String[] p = snake.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }

    private static boolean singleWidth(Method m) {
        for (Class<?> c : m.getParameterTypes()) {
            String n = c.getSimpleName();
            if (n.contains("float") || n.contains("F32")) {
                return true;
            }
        }
        return false;
    }

    /**
     * Runs the test.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        Support t = new Support("CoverageTest");
        String header = Support.read("capi/include/ricemath_paraxial.h");
        String readme = Support.read("java/README.md");
        Set<String> excepted = new HashSet<>();
        Matcher lines = Pattern.compile("(?m)^Not callable from Java:(.*)$").matcher(readme);
        while (lines.find()) {
            Matcher n = Pattern.compile("`(rm_paraxial_\\w+)`").matcher(lines.group(1));
            while (n.find()) {
                excepted.add(n.group(1));
            }
        }
        Matcher fns = Pattern.compile("(?m)^(?:int32_t|const char \\*) ?\\*?(rm_paraxial_\\w+)\\(").matcher(header);
        int seen = 0;
        while (fns.find()) {
            seen++;
            String c = fns.group(1);
            String base = c.substring("rm_paraxial_".length());
            boolean f32 = base.endsWith("_f32");
            if (f32) {
                base = base.substring(0, base.length() - 4);
            }
            String name = camel(base);
            boolean found = false;
            for (Method m : Paraxial.class.getDeclaredMethods()) {
                if (Modifier.isPublic(m.getModifiers()) && m.getName().equals(name)
                        && (singleWidth(m) == f32 || name.equals("version"))) {
                    found = true;
                }
            }
            if (found) {
                t.check(readme.contains("### `" + name + "`") || name.equals("version"), "README has no section for " + name);
                t.check(!excepted.contains(c), c + " has a method and an exception entry");
            } else {
                t.check(excepted.contains(c), c + " has no Java method and no entry in the exception list of java/README.md");
            }
        }
        t.check(seen >= 98, "functions of the header: " + seen);
        System.exit(t.finish());
    }
}
