AI Software Selector

**NOTE**

- This software is in the testing stage and is not yet fully completed
- This software does not guarentee complete accuracy for medical diagnosi, for real medical Advice see a Doctor
- Operating this software requires a valid `OPENAI API KEY`
- This software is not responsible for the loss or invalidation of other software
- Any kind of Medical/non-medical software should always be updated for the Application to work faster and better
- Improper/illegal use of the application will lead to Legal Action




A minimal Rust desktop GUI using `eframe`/`egui` to help find and (optionally) launch medical software for a given medical problem. The app now starts with a search bar where you describe the medical problem; the AI returns a JSON array of recommended applications including optional launch commands.

Requirements
- Rust toolchain (stable)
- An OpenAI-compatible API key set in `OPENAI_API_KEY` environment variable (optional — demo mode works without it)

Run

```powershell
cd ai_software_selector
cargo run --release
```


How it works
- On startup you see a search box. Enter a medical problem and press `Analyze`.
- If `OPENAI_API_KEY` is set, the app sends a prompt to the configured AI endpoint for real recommendations.
- If `OPENAI_API_KEY` is not set, the app runs in **demo mode** and returns mock medical software suggestions so you can test the full UI.
- The app parses the JSON response and shows the `Application Selection` page with `Launch` buttons.
- The `Launch` button attempts to run the provided `launch_command`. On Windows it uses `cmd /C start "" <launch_command>`; on other OSes it attempts to run the command directly. If no `launch_command` is provided the app will try to launch by the software `name`.
- A new `Manage Apps` page lets you add custom software entries (name, description, optional launch command) that appear on the selection page.
- A `Settings` page lets you configure AI request parameters: `model`, `endpoint`, `max_tokens`, and `temperature` used for analysis calls.
- A `Theme` page lets you toggle dark mode, pick an accent color, and adjust heading size for readability in clinical contexts.

UI and visual notes
- The interface uses a light, clean visual with slightly larger heading text and increased spacing for readability in clinical settings.
- App items are shown in grouped cards with a clear `Launch` button. The `Manage Apps` page shows a simple form to add items.

Notes and safety
- The launcher runs external commands — only run commands you trust. The app does not attempt to sandbox or validate arbitrary commands.
- AI responses may vary; the prompt asks for valid JSON but the AI can still return unexpected output. In that case the raw response will be shown in the UI.

Next steps & Future
- Add UI to configure model/endpoint and to preview/paranoid-validate launch commands.
- Persist and import/export the software list as CSV/JSON.
- Improve error handling, use async requests, and implement streaming responses.
