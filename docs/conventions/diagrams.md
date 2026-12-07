# Diagram Conventions

This document outlines the diagram conventions for the Typhon project.

Use diagrams when they clarify architecture, workflows, data flow, state transitions, compiler-stage
boundaries, or decision logic better than prose alone.

## Mermaid Basics

All diagrams embedded in Markdown should use fenced Mermaid blocks:

```mermaid
flowchart TD
    Start[Start] --> Done[Done]
```

Rules:

- Use `mermaid` as the fenced code block language
- Make the first line the Mermaid diagram type
- Use `%%` comments inside diagrams when a relationship needs explanation
- Keep each diagram focused on one concept
- Split large diagrams into multiple focused views
- Use meaningful node names and labels
- Avoid syntax-breaking characters in labels; quote or simplify labels when needed
- Do not rely solely on color to convey meaning

## Diagram Type Selection

| Need                          | Preferred diagram                         |
| ----------------------------- | ----------------------------------------- |
| Compiler pipeline or workflow | `flowchart`                               |
| Request or tool interaction   | `sequenceDiagram`                         |
| Domain or data model          | `classDiagram` or `erDiagram`             |
| Architecture overview         | C4 context and container diagrams         |
| Component internals           | C4 component diagrams when they add value |
| Lifecycle or parser state     | `stateDiagram-v2`                         |
| Branching history             | `gitGraph`                                |

Use the simplest diagram that communicates the point.

## C4 Architecture Diagrams

Use C4 diagrams for architecture documentation under [`docs/architecture/`](../architecture/). The
most useful levels for Typhon are:

| Level | Diagram type   | Audience     | Use for                                      |
| ----- | -------------- | ------------ | -------------------------------------------- |
| 1     | `C4Context`    | Everyone     | System context and external actors           |
| 2     | `C4Container`  | Contributors | Crates, tools, runtime, and major boundaries |
| 3     | `C4Component`  | Maintainers  | Internal crate components when helpful       |
| 4     | `C4Deployment` | Operators    | Deployment or runtime environments           |
| -     | `C4Dynamic`    | Maintainers  | Numbered flows for complex interactions      |

Context and container diagrams are usually enough. Add component diagrams only when they clarify a
real maintenance decision.

## C4 Syntax Reference

Common element forms:

```text
Person(alias, "Label", "Description")
System(alias, "Label", "Description")
System_Ext(alias, "Label", "Description")
Container(alias, "Label", "Technology", "Description")
ContainerDb(alias, "Label", "Technology", "Description")
Component(alias, "Label", "Technology", "Description")
```

Common relationship forms:

```text
Rel(from, to, "Label")
Rel(from, to, "Label", "Technology")
BiRel(from, to, "Label")
Rel_U(from, to, "Label")
Rel_D(from, to, "Label")
Rel_L(from, to, "Label")
Rel_R(from, to, "Label")
```

Use boundaries to group related elements:

```text
System_Boundary(alias, "Label") {
  Container(component, "Label", "Technology", "Description")
}
```

## Typhon Architecture Diagram Rules

- Show crate ownership and dependency direction accurately
- Keep LLVM and runtime details out of frontend diagrams unless the boundary itself is the topic
- Treat `typhon-ast` as the source of truth for node-family diagrams
- Prefer crate names exactly as they appear in Cargo manifests
- Include rationale in prose before or after the diagram
- Link related architecture documents near the diagram

## Accessibility

- Use labels that explain the relationship without depending on color
- Keep diagrams small enough to understand in rendered Markdown
- Include prose summaries for complex diagrams
- Avoid dense abbreviations unless they are defined nearby

## Mermaid Configuration

Use Mermaid frontmatter or initialization configuration only when it materially improves
readability, accessibility, or rendering compatibility. Keep configuration local to the diagram
unless the document family intentionally adopts a shared theme.

Store separate `.mmd` source files beside the relevant documentation only when a diagram is too
large or too reused to maintain comfortably inside a Markdown fence.

## Validation

Mermaid diagrams are validated primarily through Markdown rendering and review. For Markdown checks,
use:

```shell
markdownlint-cli2 <file>
prettier --check <file>
```

When a diagram is architecture-critical, preview it in a Mermaid-capable renderer before merging.
