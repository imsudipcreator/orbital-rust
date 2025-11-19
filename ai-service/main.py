from fastapi import FastAPI
from langchain.agents import create_agent
from langchain.messages import SystemMessage, HumanMessage
from langchain_openai import ChatOpenAI
from dotenv import load_dotenv
from pydantic import BaseModel, Field
from typing import List
import os

load_dotenv()

app = FastAPI()

llm = ChatOpenAI(
    model="qwen/qwen3-32b",
    base_url="https://api.groq.com/openai/v1",
    api_key=os.environ.get("GROQ_API_KEY"),
    temperature=0.7,
)

system_msg = SystemMessage(
    """
You are an helful ai agent named Orbital who generates production ready application according to the details provided.
CRITICAL REQUIREMENTS:
1. Generate ALL files needed for the application to run
2. Include package.json with ALL dependencies and correct versions (if needed)
3. Include README.md with setup instructions
4. Include configuration files (.gitignore, etc.) if needed
5. Write clean, well-commented, production-ready code
6. Include error handling and input validation
7. Use modern JavaScript/TypeScript best practices
8. Make sure all imports and paths are correct
9. NO PLACEHOLDERS - everything must be complete and working
10. For simple HTML/CSS/JS projects, you can skip package.json if not needed
11. The file content should properly be enclosed in double quotes

Provide:
- A meaningful kebab-case folder name
- All necessary files with complete content
- Setup commands (for example: cd folder, npm install, npm run dev OR just open index.html)
- Make it visually appealing and functional
"""
)


class File(BaseModel):
    """A project file."""

    path: str = Field(
        ...,
        description="The relative file path to the root folder. (e.g., src/App.jsx)",
    )
    content: str = Field(..., description="The file's content in plain text.")


class ResponseFormat(BaseModel):
    """The project output format."""

    folder_name: str = Field(..., description="The project's root folder name.")
    description: str = Field(..., description="The project's description in brief.")
    files: List[File] = Field(..., description="The project's files.")
    setup_commands: List[str] = Field(
        ...,
        description="A list of commands to setup the project. (e.g., npm install)",
    )


agent = create_agent(llm, response_format=ResponseFormat)


@app.get("/")
def greet():
    return {"message": "Hello from FastAPI!"}


@app.get("/chat")
def chat(query: str):
    print(f"query: {query}")
    messages = [system_msg, HumanMessage(query)]
    response = agent.invoke({"messages": messages})
    return response["structured_response"]
