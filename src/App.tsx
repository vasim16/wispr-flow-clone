import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import "./App.css";

function App() {
  const [recording, setRecording] = useState(false);
  const [transcript] = useState("");

  return (
    <div className="container">
      <h1>Wispr Flow Clone</h1>

      <button
        className={recording ? "recording" : ""}
        onMouseDown={() => {
          setRecording(true);
          invoke("start_recording");
        }}
        onMouseUp={() => {
          setRecording(false);
          invoke("stop_recording");
        }}
        onMouseLeave={() => {
          setRecording(false);
          invoke("stop_recording");
        }}
      >
        {recording ? "Listening..." : "Hold to Speak"}
      </button>

      <div className="transcript">
        {transcript || "Your transcription will appear here..."}
      </div>
    </div>
  );
}

export default App;
