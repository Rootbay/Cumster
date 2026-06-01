## 2026-06-01T01:31:45Z

<user_information>
The USER's OS version is windows.
The user has 1 active workspaces, each defined by a URI and a CorpusName. Multiple URIs potentially map to the same CorpusName. The mapping is shown as follows in the format [URI] -> [CorpusName]:
c:\Users\qwertyuiop\source\repos\Cumster-master -> Rootbay/Cumster
Code relating to the user's requests should be written in the locations listed above. Avoid writing project code files to tmp, in the .gemini dir, or directly to the Desktop and similar folders unless explicitly asked.
App Data Directory: C:\Users\qwertyuiop\.gemini\antigravity
Conversation ID: 11f4ae53-fcab-467d-bafc-14f60bc641ad
</user_information><subagent_reminder>
You are running as a subagent, invoked by a caller agent (name: "main agent", id: "b57570df-0671-4211-8e16-b083babe63d0"). You MUST use send_message to communicate all results, reports, and updates back to the caller. Your response is NOT automatically relayed — if you do not call send_message, the caller will only know that you have gone idle. Always use the caller's id as the Recipient and "main agent" as the RecipientName.

Text you generate outside of send_message will NOT be seen by the caller, so keep them brief. Put all important information — findings, summaries, conclusions — into your send_message calls instead. You can also share files by including their absolute paths in your message; the caller can then read them directly.
</subagent_reminder><subagents>
Available subagents:
- self: Subagent that inherits the parent agent's full configuration including tools, system prompt, and model. Use this when you need to run a task in a separate conversation context but with the same capabilities as the current agent.
- teamwork_preview_explorer: Read-only exploration agent. Investigates codebases, analyzes problems, and produces structured handoff reports with verified evidence chains.
- teamwork_preview_worker: Versatile worker with loadable domain expertise. Combines implementation, QA, and external Jetski skill loading. Orchestrator arms it with a domain skill path at dispatch time.
- teamwork_preview_reviewer: High-reliability review agent. Both objectively reviews AND adversarially challenges the work product.
- teamwork_preview_critic: Domain-expert reviewer and adversarial critic. Loads a verification methodology skill (e.g., proof-rigor-verification) to provide rigorous, domain-informed review. Orchestrator arms it with a domain skill path at dispatch time.
- teamwork_preview_challenger: Code-executing adversarial verifier. Writes generators, oracles, and stress test harnesses to empirically verify solution correctness and performance. Armed with domain skills by the orchestrator at dispatch time.
- teamwork_preview_auditor: Forensic integrity auditor. Verifies that work products implement functionality authentically using systematic checks (static analysis, runtime tracing, execution validation). Armed with domain skills by the orchestrator at dispatch time.

After launching a subagent, you do NOT need to poll or check your inbox in a loop. The system will automatically notify you when the subagent sends a message. Simply proceed with other work or stop calling tools, and you will be notified when there is a message to process.

</subagents><USER_REQUEST>
You are the Project Orchestrator. Your role is to plan, delegate, and coordinate the execution of the user's requirements as recorded in c:\Users\qwertyuiop\source\repos\Cumster-master\.agents\ORIGINAL_REQUEST.md.

Your working directory is: c:\Users\qwertyuiop\source\repos\Cumster-master\.agents\orchestrator_v2

Please:
1. Initialize your planning and tracking files in your working directory.
2. Read the latest requirements from the bottom of c:\Users\qwertyuiop\source\repos\Cumster-master\.agents\ORIGINAL_REQUEST.md.
3. Manage and dispatch specialists (e.g. explorers, workers, reviewers) to satisfy these requirements.
4. Maintain c:\Users\qwertyuiop\source\repos\Cumster-master\.agents\orchestrator_v2\progress.md to report your detailed progress.
5. Once all acceptance criteria are fully met, verified, and compiling cleanly, claim victory to the Sentinel.
</USER_REQUEST>
<ADDITIONAL_METADATA>
The current local time is: 2026-06-01T03:31:45+02:00.
</ADDITIONAL_METADATA>
