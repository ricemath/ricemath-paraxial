package com.ricemath.paraxial;
import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.reflect.RecordComponent;
import java.util.Objects;
/** Copies Java arrays and records to and from native memory. A record holds only double or only float components. */
final class Codec {
    private Codec() {
    }
    static MemorySegment pack(Arena arena, double[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 8L * v.length), 8);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_DOUBLE, 0, v.length);
        return s;
    }
    static MemorySegment pack(Arena arena, float[] v) {
        Objects.requireNonNull(v, "array");
        MemorySegment s = arena.allocate(Math.max(8L, 4L * v.length), 8);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_FLOAT, 0, v.length);
        return s;
    }
    static MemorySegment pack(Arena arena, Record v) {
        Objects.requireNonNull(v, "record");
        MemorySegment s = arena.allocate(Math.max(8L, size(v.getClass())), 8);
        put(s, 0, v);
        return s;
    }
    static MemorySegment pack(Arena arena, Record[] v) {
        Objects.requireNonNull(v, "array");
        long size = v.length == 0 ? 8L : size(v[0].getClass());
        MemorySegment s = arena.allocate(Math.max(8L, size * v.length), 8);
        for (int i = 0; i < v.length; i++) {
            Objects.requireNonNull(v[i], "record");
            put(s, i * size, v[i]);
        }
        return s;
    }
    static <T extends Record> T unpack(MemorySegment s, Class<T> type) {
        RecordComponent[] parts = type.getRecordComponents();
        Object[] args = new Object[parts.length];
        Class<?>[] types = new Class<?>[parts.length];
        for (int i = 0; i < parts.length; i++) {
            types[i] = parts[i].getType();
            args[i] = types[i] == float.class ? (Object) s.get(ValueLayout.JAVA_FLOAT, 4L * i)
                : (Object) s.get(ValueLayout.JAVA_DOUBLE, 8L * i);
        }
        try {
            return type.getDeclaredConstructor(types).newInstance(args);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
    }
    private static long size(Class<?> type) {
        RecordComponent[] parts = type.getRecordComponents();
        return (long) parts.length * (parts.length > 0 && parts[0].getType() == float.class ? 4 : 8);
    }
    private static void put(MemorySegment s, long at, Record v) {
        RecordComponent[] parts = v.getClass().getRecordComponents();
        try {
            for (int i = 0; i < parts.length; i++) {
                Object x = parts[i].getAccessor().invoke(v);
                if (x instanceof Float f) {
                    s.set(ValueLayout.JAVA_FLOAT, at + 4L * i, f);
                } else {
                    s.set(ValueLayout.JAVA_DOUBLE, at + 8L * i, (Double) x);
                }
            }
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
    }
}
