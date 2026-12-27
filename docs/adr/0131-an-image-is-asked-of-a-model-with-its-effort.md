# 0131. An image is asked of a model with its effort, as anything else

- Status: Accepted
- Date: 2026-12-27

## Context

[ADR-0127](0127-images-are-drawn-by-the-agents-plans.md) has images drawn by an agent the owner is signed in to, on its
plan. The desktop's page then offered the drawing tools alone: GPT Image, Nano Banana, Grok Imagine. The owner wants the
choice they have everywhere else, a model and its effort, whoever the maker is.

An agent does not let one choose its drawing tool. What is chosen is the model that receives the request, thinks it through
and calls the tool.

## Decision

**An image is asked of a model of Codex, Antigravity or Grok Build, with its effort**, through the same two menus as a
conversation, on the desktop and on the phone. The maker's own tool then draws, and its name is said beside the model's.

**The choice belongs to the Library's image**: it changes neither the model nor the effort of the chats and threads.

**The list is what each signed-in agent declares**, its efforts and its fast mode too. No name is written in the client.

## Alternatives considered

- **The drawing tool alone**: truer to what draws, and no way to ask for more care.
- **A quality, a size and a count, as in the makers' interfaces for programs**: what an agent's tool allows of them is not
  known, and is less ([ADR-0127](0127-images-are-drawn-by-the-agents-plans.md)).

## Consequences

- More effort costs more of the plan. Whether it gives a better image is not known.
- An agent that lets its tool be chosen one day gains a third choice.

## Validation and reconsideration

The makers' documentation was read on 2026-12-27: Codex's and Antigravity's models with their efforts, Grok Build's.
No image was asked for. Before it is built, the same request is tried at the lowest and the highest effort of each, with the
owner's go; if nothing differs, the effort leaves this menu.
