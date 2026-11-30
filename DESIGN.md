# AskMalkia

> Local private AI agent for the consumer

The Agentic era is upon us. Agents can simplify tasks and improve productivity but the agentic UX on Solana is yet to be improved for common folk.

Malkia is a mobile AI assistant that runs a small local model and lets users install verified extensions, such as payments and ramps, that interact with Solana as the intermediate settlement and trust layer. The runtime holds permissions, the wallet holds funds, and every payment needs biometric approval. The local assistant can interact with the outside world using MCP/A2A or extensions that can connect to larger AI endpoints for complex processing.

## Use Cases

- Travel and Tourism (Scan QR in foreign language and translate to user language then user is shown a prompt to pay a certain amount, etc)
- Hospitality for example hotel endpoints for check-in, room service, tipping and concierge translation
- Retail and ecommerce, (shop a new dress from X enpoint and sort dresses based on Y size, Z cost and B shipping
- Recurring settlements like utilities, subscriptions, airtime/mobile data purchase etc.
- Remittance and family transfers (Send 20 USDC to Mom from my address book) 
- Freelancer and creators agent (create an invoice for 1000 USDC for X company)
- Receive notifications from blogs on news and converts the text to audio locally in their own local language for consumption on the go or visual summaries of large text
- Connect with trading platforms that have an MCP server allowing the user to choose what to invest and trade and give simple summaries for common folk to understand trading patterns
- Scam checks
- Events (shop for event tickets for this upcoming movie)

There are many more activities that agents can interact with...

## Current State of agents

Most agents on Solana are limited to a small scope like trading and some require a user to:

- go through a complex setup with jargon they they don't understand
- are limited to desktop PC LLM inference especially because most target trading and coding
- undestanding which LLM to download and understand what parameters mean like 0.7B, 2B, 4B etc
- what settings to use for the LLM (like temperate, max new tokens, etc)
- how to load it to the installed inference engine (assuming they new which inference engine to download in the first place)

The barrier to entry is high for local first private models due to their complex requirements. The only agent directed at everyday consumers is Meta Muse since dots, grok bot and duet are targeted at enterprise customers. 

The approach that Meta Muse uses has made most of it's users install on a secondary device since they don't trust Muse on their primary device. This is not speculation as Muse demands a lot of ondevice permissions and has been caught executing commands that the user never instructed it to.

- [Meta’s New Muse AI Agent Read My Private Messages. I Never Asked It To](https://www.inc.com/jason-aten/metas-new-muse-ai-agent-read-my-private-messages-i-never-asked-it-to/91408202)
- [As Meta bets big on Muse AI agent, early safety mishaps surface](https://www.reuters.com/investigations/meta-bets-big-muse-ai-agent-early-safety-mishaps-surface-2026-11-18/)
- [Grok Bot took unapproved actions, ignored orders to stop, and then denied it](https://arstechnica.com/security/2026/11/grok-bot-took-unapproved-actions-ignored-orders-to-stop-and-then-denied-it/)

Various institutions have began blocking consumer AI agents since they take over user accounts instead of executing only a subset of commands. This is common as AI companies are pitching to consumers their agents can do anything hence the broad access to user accounts.

Reference: [Not so fast, bot: Companies are banning AI agents. Here's the list](https://africa.businessinsider.com/news/not-so-fast-bot-companies-are-banning-ai-agents-heres-the-list/n8l8tyc)

Blocking agents is expected to increase in the future as consumers expect the institutions the agents are interacting with to be liable for any issues encountered while the institutions want to reduce their liability to said issues.

## Why Now

Here's a full "Why Now" section built from your research notes. I've kept your opening and woven in the three forces that make timing credible: the trust vacuum left by incumbent agents, institutional blocking creating demand for a different architecture, and the maturing of the enabling tech stack. I've also kept your own honesty caveat, since funders tend to reward it rather than penalise it.

## Why Now

1. Consumer agents are arriving everywhere except where the next billion users are. Adoption of AI agents is accelerating in coding and trading, but consumer adoption; especially outside the United States, is lagging. Users in emerging markets interact with services through telecom operators, mobile money, agency banking and informal retail, none of which today's agent products are designed for. 

   The only consumer-directed agent, Meta Muse, has responded by demanding broad on-device permissions and users have responded by installing it on a secondary device they don't trust. That is a market signalling loudly, that it wants an agent it *can* trust on the device that matters

2. Trust failures at the incumbents just created the opening. Malkia's core thesis is a  runtime that holds permissions, the wallet holds funds, every payment needs biometric approval, and the audit log is written by the runtime, not the model. This is a direct architectural answer to exactly these documented failures.

3. Institutions are already banning agents, and that trend favours narrow-permission architecture
4. The local-first stack finally fits in a pocket and user's or Malkia's runtime can choose the appropriate parameter for the model ranging from 0.7Billion to 8 billion parameters
5. Payments rails are ready, trust is the missing layer. Solana already has strong international payment models, allowing local companies and developers to connect their off-ramp platforms to settle for small businesses is what is missing yet Solana is a solid settlement layer
6. Local laws are prohibiting international companies from interacting with local banking platforms routed through blockchains. Allowing local registered businesses and developers to do this greatly reduces barrier to entry as governments tighten regulations around cryptocurrency. Malkia assistant offers a discovery and interaction layer while local platforms handle compliance and remittance.

## Malkia's Runtime and UX Solution 

### The User Experience

Malkia uses the best agentic AI for simple decision making and tool calling locally (currently Minicpm5 and Qwen3.5 series). This ensures the user doesn't have to guess what is best for them and the runtime simply downloads the models and loads all of it's weights with the best default configuration.

In short loading a model is just opening the app and letting the runtime download the model locally.

### Sandboxing

Malkia's runtime uses wasm32-wasip2 for sandboxxing code while running it at near native speed. Wasm32-wasip2 also allows a developer to access async code , networking etc unlike the limitations of WASM in the browser.

Wasm32-wasip2 snadboxing allows running foreign code locally on the device. This in turn allows a market place of extensions that can execute any code as long as it is within the sandbox therefore not requiring a developer to implement MCP or A2A, they can just implement the required functionality in a web assembly module and the user can simply download it from the market place.

This design also allows developers to implement what they want a user to interact with on their site instead of blocking everything as discussed in the above risks.

Using web assembly also allows a user to code in any language that translates to web assembly while the app handles the UI significantly reducing barrier to entry. Developers don't need to learn Rust :)

A malicious extension trying to circumvent the sandbox has it's process killed immediately and the issue is reported to the user using notifications.

### Market place

The market place allows developers to build WASM extensions that comply with there organization's AI agent policy while following local laws for KYC, AML, charge backs, etc.

The market place would authenticate developers of extensions sensitive declared sensitive using a third party KYC partner where required. The extension is also validated to have been signed by the public key declared on a domain's TXT record (improves authentication since most domain registrars require 2 factor authentication to change domain records which costing the developer nothing compared to onchain records).

Developers can also create extensions for offline use. 

### Permissions Runtime

As part of the Malkia runtime, the permissions runtime gives a user total control of what an extension can do. A user can:

- Allow one or a few contacts to be found by an extension
- Allow one or more files to be accessed (while abstracting the storage access framework on android)
- Allow or block network access
- Background access since users want long battery life to avoid malicious extensions draining battery
- Access to user accounts logged into the system
- Access to calendar
- Access to notifications for a particular app or actions from server notifications that wake up the extension (must match signature from DNS public key)
- Alarms that remind a user for example to renew a subscription before a certain time



## Bringing millions of users to Solana

Solana is the perfect blockchain for this due to it's high speed and low cost. Current barrier to entry is on-ramp and off-ramp because most project want to be every single part of the transaction process. Malkia takes a different approach by allowing the user to choose an on-ramp close in their country and off-ramp in their current country, say for example during travel while each side follows KYC/AML and Solana being the unification layer.

This design significantly lowers the transaction costs because a user can select the institution that favours their pocket compared to a lot of onchain project that take a percentage fee. In small quantities a percentage can make things cheap but on normal day to day offline activities, the fees can be tens or hundreds of dollars defeating the purpose of an affordable fast blockchain.

Developers are also unencumbered by MCP/A2A decisions, they can simply implement a WASM plugin with their API design as long as it does not violate the sandbox requirements.

Users get a simple user experience out-of-the-box and get to experience convenience, compliance and accountability.
