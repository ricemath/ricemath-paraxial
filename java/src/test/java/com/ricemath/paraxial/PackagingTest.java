package com.ricemath.paraxial;

import java.util.List;
import java.util.regex.Pattern;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;
import org.w3c.dom.Element;
import org.w3c.dom.NodeList;

/** Checks Maven metadata and the tag-only release workflow without network access. */
public final class PackagingTest {
    private PackagingTest() {
    }
    private static String text(Element root, String tag) {
        NodeList nodes = root.getElementsByTagName(tag);
        return nodes.getLength() == 0 ? "" : nodes.item(0).getTextContent().trim();
    }
    /**
     * Checks the metadata and workflow, or prints the native resource platform.
     * @param args {@code platform} to print the resource platform
     * @throws Exception if XML cannot be read
     */
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            System.out.println(Native.platform());
            return;
        }
        Support t = new Support("PackagingTest");
        DocumentBuilderFactory factory = DocumentBuilderFactory.newInstance();
        factory.setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true);
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_DTD, "");
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_SCHEMA, "");
        Element root = factory.newDocumentBuilder().parse(Support.root().resolve("java/pom.xml").toFile())
                .getDocumentElement();
        t.check(text(root, "groupId").equals("com.ricemath"), "groupId");
        t.check(text(root, "artifactId").equals("ricemath-paraxial"), "artifactId");
        var version = Pattern.compile("(?m)^version = \"([^\"]+)\"").matcher(Support.read("Cargo.toml"));
        t.check(version.find() && text(root, "version").equals(version.group(1)), "Cargo version");
        for (String field : List.of("name", "description", "url", "developers", "connection", "developerConnection")) {
            t.check(!text(root, field).isEmpty(), "Central metadata: " + field);
        }
        t.check(text(root, "url").equals("https://ricemath.com"), "project URL");
        t.check(root.getElementsByTagName("dependency").getLength() == 0, "no dependencies");
        NodeList licenses = root.getElementsByTagName("license");
        t.check(licenses.getLength() == 2 && text((Element) licenses.item(0), "name").equals("MIT")
                && text((Element) licenses.item(1), "name").equals("Apache-2.0"), "dual license");
        String pom = Support.read("java/pom.xml");
        for (String plugin : List.of("maven-source-plugin", "jar-no-fork", "maven-javadoc-plugin", "central-publishing-maven-plugin")) {
            t.check(pom.contains(plugin), "publication plugin " + plugin);
        }
        String workflow = Support.read(".github/workflows/maven.yml");
        t.check(workflow.contains("tags: ['v*']") && workflow.contains("workflow_dispatch:"), "release triggers");
        String publish = workflow.substring(workflow.indexOf("\n  publish:\n"));
        t.check(publish.contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')"),
                "publish on tag push only");
        t.check(publish.contains("environment: maven-central"), "protected environment");
        t.check(publish.contains("needs: replay"), "all jar replays precede publish");
        t.check(publish.contains("Missing Maven Central secret") && publish.contains("already on Maven Central"),
                "missing secrets and existing version are explicit");
        for (String line : workflow.split("\n")) {
            String trimmed = line.strip().replaceFirst("^- ", "");
            if (trimmed.startsWith("uses:")) {
                t.check(trimmed.matches("uses: [\\w-]+/[\\w-]+@[0-9a-f]{40} # .+"), "pinned action: " + line);
                t.check(!trimmed.contains("ricemath/") && !trimmed.contains("/.github/workflows/"), "own workflow");
            }
        }
        String c = Support.read(".github/workflows/c-release.yml");
        var targets = Pattern.compile("target: ([\\w-]+)\\s+os: ([\\w.-]+)").matcher(c);
        java.util.Set<String> pairs = new java.util.LinkedHashSet<>();
        while (targets.find()) {
            pairs.add(targets.group(1) + " " + targets.group(2));
        }
        int count = 0;
        for (String pair : pairs) {
            String[] p = pair.split(" ");
            if (p[0].equals("aarch64-pc-windows-msvc")) {
                continue; // the C archives have Windows on ARM64; the jar has no native library for it
            }
            t.check(workflow.contains("target: " + p[0] + "\n            os: " + p[1]),
                    "same real runner for " + p[0]);
            count++;
        }
        t.check(pairs.size() == 6, "C matrix has six distinct platforms");
        t.check(count == 5, "jar matrix covers the five jar platforms");
        System.exit(t.finish());
    }
}
