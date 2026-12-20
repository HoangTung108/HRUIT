#include <iostream>
#include <string_view>
#include <chrono>
#include <thread>

int main(int argc, char** argv) {
    std::cout << "hruit C++ app pipeline";
    if (argc > 1) std::cout << ": " << std::string_view(argv[1]);
    std::cout << '\n';
    std::cout << "hruit: display delay 5s\n";
    std::this_thread::sleep_for(std::chrono::seconds(5));
    return 0;
}
