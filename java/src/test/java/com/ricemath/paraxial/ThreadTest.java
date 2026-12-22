package com.ricemath.paraxial;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;

/** Calls the library from 4 threads at once; every thread must get the single-thread results and errors. */
public final class ThreadTest {
    private ThreadTest() {
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a thread fails
     */
    public static void main(String[] args) throws Exception {
        Support t = new Support("ThreadTest");
        Paraxial.Image expected = Paraxial.thinLensImage(0.1, 0.3);
        ExecutorService pool = Executors.newFixedThreadPool(4);
        List<Future<Integer>> jobs = new ArrayList<>();
        for (int k = 0; k < 4; k++) {
            final int id = k;
            jobs.add(pool.submit(() -> {
                int bad = 0;
                for (int i = 0; i < 2000; i++) {
                    if (!Paraxial.thinLensImage(0.1, 0.3).equals(expected)) {
                        bad++;
                    }
                    if (Paraxial.propagation((double) i + id).b() != (double) i + id) {
                        bad++;
                    }
                    try {
                        Paraxial.propagation(Double.NaN);
                        bad++;
                    } catch (ParaxialException e) {
                        if (!e.field().equals("distance")) {
                            bad++;
                        }
                    }
                }
                return bad;
            }));
        }
        for (Future<Integer> job : jobs) {
            t.check(job.get() == 0, "a thread got a wrong result");
        }
        pool.shutdown();
        System.exit(t.finish());
    }
}
