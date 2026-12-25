package com.ricemath.paraxial;
/** Runs every test program in a fresh process and stops with a status that is not zero when one fails. */
public final class AllTests {
    private AllTests() {
    }
    /**
     * Runs the tests.
     *
     * @param args not used
     * @throws Exception when a child process fails to start
     */
    public static void main(String[] args) throws Exception {
        int bad = 0;
        String exe = java.nio.file.Path.of(System.getProperty("java.home"), "bin", "java").toString();
        for (String test : new String[] {"CoverageTest", "ModesReplayTest", "UncertainTest", "MeasuredOverloadTest", "ReplayTest", "ErrorTest", "ThreadTest", "ReadmeExampleTest"}) {
            Process p = new ProcessBuilder(exe, "--enable-native-access=ALL-UNNAMED",
                    "-Dricemath.paraxial.lib=" + System.getProperty("ricemath.paraxial.lib", ""),
                    "-Dricemath.root=" + System.getProperty("ricemath.root", "."), "-cp",
                    System.getProperty("java.class.path"), "com.ricemath.paraxial." + test).inheritIO().start();
            if (p.waitFor() != 0) {
                bad++;
            }
        }
        System.exit(bad == 0 ? 0 : 1);
    }
}
