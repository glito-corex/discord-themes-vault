@echo off
cd /d "%~dp0"
if not exist node_modules (
  echo Installation des dependances, patiente un peu...
  call npm install
)
call npm start
