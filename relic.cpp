#include <filesystem>
#include <iostream>
#include <fstream>
#include <string>
#include <unordered_map>

namespace fs = std::filesystem;

void init(const fs ::path& currentDir) {
    fs::path objectsDir = currentDir / ".reliquary" / "objects";
    fs:: create_directories(objectsDir);

    std::ofstream outFile(objectsDir / ".ignore");

    if (outFile.is_open()){
        outFile << "main\n";
        outFile << ".vscode\n";
        outFile << ".reliquary\n";
    }
    
    std::cout << "Syncing directory :: " << currentDir << "\n";

}

int main() {
    fs::path USER_DIRECTORY = fs::current_path();
    
    init(USER_DIRECTORY);

    fs::path ignoreFilePath = USER_DIRECTORY / ".reliquary" / "objects" / ".ignore";
    std:: ifstream inFile(ignoreFilePath);
    
    if (!inFile.is_open()){
        std::cerr << "ERROR: Could not open file\n";
        return 1;
    }
    std::unordered_map<std::string, int> ignore;
    std::string line;

    while (std::getline(inFile, line)){
        if(!line.empty()){
            ignore[line]++;
        }
    }
    for (const auto& [key, value] : ignore){
        std::cout << key << ": " << value << "\n ";
    }



    return 0;
}