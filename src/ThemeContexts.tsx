import { createContext, useContext, useState, useEffect } from 'react';

type Theme = 'dark' | 'light';
interface ThemeCtx {
    theme: Theme;
    toggle: () => void;
}
const ThemeContext = createContext<ThemeCtx>({
    theme: 'dark',
    toggle: () => { }
});

export const ThemeProvider: React.FC<{ children: React.ReactNode }> = ({ children }) => {
    const [theme, setTheme] = useState<Theme>('dark');

    // Persist choice in localStorage
    useEffect(() => {
        const stored = localStorage.getItem('theme') as Theme | null;
        if (stored) setTheme(stored);
    }, []);

    const toggle = () => {
        const next = theme === 'dark' ? 'light' : 'dark';
        setTheme(next);
        localStorage.setItem('theme', next);
    };

    // Apply CSS class to <html>
    useEffect(() => {
        document.documentElement.classList.toggle('dark', theme === 'dark');
    }, [theme]);

    return (
        <ThemeContext.Provider value={{ theme, toggle }}>
            {children}
        </ThemeContext.Provider>
    );
};

export const useTheme = () => useContext(ThemeContext);
