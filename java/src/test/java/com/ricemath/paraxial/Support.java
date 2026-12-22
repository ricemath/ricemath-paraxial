package com.ricemath.paraxial;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Checks and file helpers for the test programs. A failure is collected and printed at the end. */
final class Support {
    private final String name;
    private final List<String> failures = new ArrayList<>();
    private int checks;

    Support(String name) {
        this.name = name;
    }

    /** Gives the root of the repository (the system property ricemath.root, else the working directory). */
    static Path root() {
        return Path.of(System.getProperty("ricemath.root", "."));
    }

    static String read(String relative) {
        try {
            return Files.readString(root().resolve(relative), StandardCharsets.UTF_8);
        } catch (IOException e) {
            throw new IllegalStateException("cannot read " + relative, e);
        }
    }

    /** Parses a number of a fixture file. */
    static double number(String text) {
        return switch (text) {
            case "inf", "+inf", "Infinity" -> Double.POSITIVE_INFINITY;
            case "-inf", "-Infinity" -> Double.NEGATIVE_INFINITY;
            case "nan", "NaN" -> Double.NaN;
            default -> Double.parseDouble(text);
        };
    }

    static double[] numbers(String text) {
        if (text.equals("-") || text.isEmpty()) {
            return new double[0];
        }
        String[] parts = text.split(";");
        double[] out = new double[parts.length];
        for (int i = 0; i < parts.length; i++) {
            out[i] = number(parts[i]);
        }
        return out;
    }

    void check(boolean ok, String message) {
        checks++;
        if (!ok && failures.size() < 40) {
            failures.add(message);
        } else if (!ok) {
            failures.add(null);
        }
    }

    /** Prints the result and stops the process with a status that is not zero when a check failed. */
    int finish() {
        for (String f : failures) {
            if (f != null) {
                System.err.println(name + ": FAIL " + f);
            }
        }
        System.out.println(name + ": " + checks + " checks, " + failures.size() + " failures");
        return failures.isEmpty() ? 0 : 1;
    }
}
