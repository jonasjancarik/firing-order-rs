// Read 10 ms control blocks from stdin. Default to the original TDI demo.
#include <iostream>
#define FIRING_ORDER_NO_APP
#include "../../firing-order.cpp"

int main(int argc, char** argv) {
    const std::string name = argc > 1 ? argv[1] : "1.9 TDI";
    for (const auto& spec : makeEngines()) {
        if (spec.name != name) continue;
        Engine engine(spec);
        Studio studio;
        WavWriter wav;
        if (!wav.open(argc > 2 ? argv[2] : "reference.wav")) return 2;
        double rpm, gas;
        int cut;
        float block[960];
        while (std::cin >> rpm >> gas >> cut) {
            engine.hold(rpm, gas, cut != 0);
            studio.render(engine, block, 480);
            wav.write(block, 960);
        }
        wav.close();
        return 0;
    }
    return 1;
}
