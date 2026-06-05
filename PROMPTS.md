# Quizzer — AI Quiz Generator Prompt

Paste this into any LLM to generate a quiz file for `quizzer`.

---

Generate a quiz as a YAML file for the Quizzer app. Output **only** valid YAML.

Schema:

```yaml
title: &quot;&lt;quiz title&gt;&quot;
shuffle: true            # randomize question order at runtime
show_explanation: true   # show explanation after each answer

questions:

- type: multiple_choice      # exactly ONE correct choice
    text: &quot;&lt;question&gt;&quot;
    choices: [&quot;&lt;a&gt;&quot;, &quot;&lt;b&gt;&quot;, &quot;&lt;c&gt;&quot;, &quot;&lt;d&gt;&quot;]
    answer: 1                  # 0-based index of the correct choice
    explanation: &quot;&lt;why&gt;&quot;

- type: multiple_select      # one OR MORE correct choices
    text: &quot;&lt;question&gt;&quot;
    choices: [&quot;&lt;a&gt;&quot;, &quot;&lt;b&gt;&quot;, &quot;&lt;c&gt;&quot;, &quot;&lt;d&gt;&quot;]
    answers: [0, 2]            # 0-based indices of all correct choices
    explanation: &quot;&lt;why&gt;&quot;

- type: true_false
    text: &quot;&lt;statement&gt;&quot;
    answer: true               # or false
    explanation: &quot;&lt;why&gt;&quot;

- type: fill_blank
    text: &quot;&lt;sentence with ___ where the blank is&gt;&quot;
    answer: &quot;cargo&quot;
    case_sensitive: false      # optional, defaults to false
    explanation: &quot;&lt;why&gt;&quot;
```

Rules:
- Use 0-based indices for `answer` / `answers`.
- Use 2–5 choices for choice/select questions.
- Always include an `explanation`.
- Mix the four question types.

Topic: <PUT YOUR TOPIC HERE>
