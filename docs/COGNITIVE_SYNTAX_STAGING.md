# SyntraLang Cognitive Syntax

Status: **initial cognitive syntax forms implemented; semantics remain partial**

This document describes cognitive-oriented syntax represented in the borrowed AST and recognized by the parser. It does not claim a complete cognitive runtime, planner, authorization system, or probabilistic type system.

## Design boundary

The lexer remains keyword-light. Cognitive words are identifiers at the lexical layer. The parser recognizes selected structural forms and produces borrowed AST nodes. Structural validation and semantic verification are separate phases.

The implemented forms include intent, goal, effects, uncertainty, and governance.

## Intent and goals

~~~syntra
intent mission {
    motive "deliver safely"
    goal deploy {
        description "production release"
        priority 10
        condition ready
        target deploy()
    }
}
~~~

An intent is a named declaration with generic identifier/string or identifier/block members and structured cognitive blocks. Goal nodes preserve description, priority, condition, and target expressions. Parsing does not prove that a goal is achievable.

## Effects

~~~syntra
effects { Pure, Network, IO }
~~~

The parser stores effect names. This syntax is not a runtime permission grant; effect semantics and runtime enforcement remain separate.

## Uncertainty

~~~syntra
uncertainty {
    confidence 0.95
    assumption "staging matches production"
    evidence assess()
    source "telemetry"
}
~~~

The AST distinguishes confidence, assumption, evidence, and source. Calibration, evidence quality, and a complete probabilistic type system remain future work.

## Governance

~~~syntra
governance {
    requires operator
    approval reviewer
    policy "production-change"
    constraint risk <= 0.2
}
~~~

Governance nodes preserve requirements, approval labels, policy strings, and constraint expressions. A parsed approval label is not evidence that an authorized human or service approved an operation.

## Safety boundary

The parser does not authenticate an operator, issue or validate approval credentials, grant runtime capabilities, enforce host permissions, execute actions, or prove a policy safe. Those guarantees require separately verified semantic and runtime components.

## Remaining work

Broader grammar conformance, stronger AST invariants, semantic rule completeness, calibration/evidence contracts, fuzz/property testing, and compatibility policy remain future work.
